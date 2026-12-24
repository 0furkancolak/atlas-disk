//! The full screen interface: scan progress first, then the treemap.

mod keys;
mod view;

use std::io;
use std::process;
use std::thread;
use std::time::{Duration, Instant};

use ratatui::crossterm::cursor::Show;
use ratatui::crossterm::event::{self, Event};
use ratatui::crossterm::execute;
use ratatui::{DefaultTerminal, Frame};
use signal_hook::consts::{SIGHUP, SIGINT, SIGQUIT, SIGTERM};
use signal_hook::iterator::Signals;

use crate::browser::Browser;
use crate::plain;
use crate::scan::{Scan, Target};
use keys::Action;

/// Shells report a program that a signal ended as 128 plus the signal number.
const SIGNAL_EXIT_BASE: i32 = 128;
/// How long the program waits for a key before it checks the scan again.
const TICK: Duration = Duration::from_millis(100);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    Finished,
    /// The user left during the scan.
    Interrupted,
}

/// Why the user left the treemap.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Request {
    Quit,
    Rescan,
}

enum Input {
    Action(Action),
    /// Nothing to do, but the screen may have to be drawn again.
    Redraw,
    Nothing,
}

/// Shows a scan that was started for `target`, which is scanned again on request.
pub fn run(target: &Target, scan: Scan) -> io::Result<Outcome> {
    exit_on_signals()?;
    let mut terminal = start_terminal()?;
    let result = run_screens(&mut terminal, target, scan);
    ratatui::try_restore()?;

    let Some(browser) = result? else { return Ok(Outcome::Interrupted) };
    plain::write_omissions(browser.report(), &mut io::stderr())?;
    Ok(Outcome::Finished)
}

fn start_terminal() -> io::Result<DefaultTerminal> {
    let _screen = io::stdout().lock();
    ratatui::try_init()
}

/// Draws one frame. The lock keeps a signal from restoring the terminal halfway through.
fn draw(terminal: &mut DefaultTerminal, content: impl FnOnce(&mut Frame)) -> io::Result<()> {
    let _screen = io::stdout().lock();
    terminal.draw(content)?;
    Ok(())
}

/// Restores the terminal and ends the program when it is told to stop or its terminal is closed.
/// This has its own thread, because reading keys from a closed terminal never returns.
fn exit_on_signals() -> io::Result<()> {
    let mut signals = Signals::new([SIGHUP, SIGINT, SIGQUIT, SIGTERM])?;
    thread::Builder::new().name("signals".to_string()).spawn(move || {
        if let Some(signal) = signals.forever().next() {
            // Waits for a frame that is being drawn, and lets no other one start before the exit.
            let _screen = io::stdout().lock();
            // Fails when the terminal is gone, and then there is nothing to restore.
            let _ = ratatui::try_restore();
            // Normally the dropped terminal does this, but `exit` drops nothing.
            let _ = execute!(io::stdout(), Show);
            process::exit(SIGNAL_EXIT_BASE + signal);
        }
    })?;
    Ok(())
}

/// Returns nothing when the user left before the scan was complete.
fn run_screens(terminal: &mut DefaultTerminal, target: &Target, scan: Scan) -> io::Result<Option<Browser>> {
    // The first poll starts to watch for size changes. One that came before it would go unnoticed.
    event::poll(Duration::ZERO)?;
    if show_progress(terminal, &scan)? == Outcome::Interrupted {
        scan.cancel();
        return Ok(None);
    }
    let mut browser = Browser::new(scan.finish());
    let mut notice = None;
    while browse(terminal, &mut browser, notice.take())? == Request::Rescan {
        notice = rescan(terminal, target, &mut browser)?;
    }
    Ok(Some(browser))
}

/// Returns a notice if the browser keeps showing the earlier scan.
fn rescan(
    terminal: &mut DefaultTerminal,
    target: &Target,
    browser: &mut Browser,
) -> io::Result<Option<String>> {
    let scan = match target.scan() {
        Ok(scan) => scan,
        Err(error) => return Ok(Some(format!("Could not scan again: {error}"))),
    };
    if show_progress(terminal, &scan)? == Outcome::Interrupted {
        scan.cancel();
        return Ok(Some("Scan cancelled, this is the earlier one".to_string()));
    }
    browser.replace_report(scan.finish());
    Ok(None)
}

fn show_progress(terminal: &mut DefaultTerminal, scan: &Scan) -> io::Result<Outcome> {
    let started = Instant::now();
    while !scan.wait(Duration::ZERO) {
        draw(terminal, |frame| view::draw_progress(frame, &scan.progress(), started.elapsed()))?;
        if matches!(next_input()?, Input::Action(Action::Quit)) {
            return Ok(Outcome::Interrupted);
        }
    }
    Ok(Outcome::Finished)
}

/// The notice disappears with the next key that does something.
fn browse(
    terminal: &mut DefaultTerminal,
    browser: &mut Browser,
    mut notice: Option<String>,
) -> io::Result<Request> {
    draw(terminal, |frame| view::draw_browser(frame, browser, notice.as_deref()))?;
    loop {
        let input = next_input()?;
        if matches!(input, Input::Action(_)) {
            notice = None;
        }
        match input {
            Input::Action(Action::Quit) => return Ok(Request::Quit),
            Input::Action(Action::Rescan) => return Ok(Request::Rescan),
            Input::Action(Action::Select(movement)) => browser.select(movement),
            Input::Action(Action::Open) => browser.open_selected(),
            Input::Action(Action::Leave) => browser.leave_folder(),
            Input::Redraw => {}
            Input::Nothing => continue,
        }
        draw(terminal, |frame| view::draw_browser(frame, browser, notice.as_deref()))?;
    }
}

fn next_input() -> io::Result<Input> {
    if !event::poll(TICK)? {
        return Ok(Input::Nothing);
    }
    Ok(match event::read()? {
        Event::Key(key) => keys::action_for(key).map_or(Input::Nothing, Input::Action),
        Event::Resize(..) => Input::Redraw,
        _ => Input::Nothing,
    })
}
