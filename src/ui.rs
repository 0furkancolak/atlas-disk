//! The full screen interface: scan progress first, then the treemap.

mod browser;
mod keys;
mod view;

use std::io;
use std::process;
use std::thread;
use std::time::{Duration, Instant};

use ratatui::DefaultTerminal;
use ratatui::crossterm::cursor::Show;
use ratatui::crossterm::event::{self, Event};
use ratatui::crossterm::execute;
use signal_hook::consts::{SIGHUP, SIGINT, SIGQUIT, SIGTERM};
use signal_hook::iterator::Signals;

use crate::plain;
use crate::scan::{Scan, ScanReport};
use browser::Browser;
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

enum Input {
    Action(Action),
    /// Nothing to do, but the screen may have to be drawn again.
    Redraw,
    Nothing,
}

pub fn run(scan: Scan) -> io::Result<Outcome> {
    exit_on_signals()?;
    let mut terminal = ratatui::try_init()?;
    let result = run_screens(&mut terminal, scan);
    ratatui::try_restore()?;

    let Some(report) = result? else { return Ok(Outcome::Interrupted) };
    plain::write_omissions(&report, &mut io::stderr())?;
    Ok(Outcome::Finished)
}

/// Restores the terminal and ends the program when it is told to stop or its terminal is closed.
/// This has its own thread, because reading keys from a closed terminal never returns.
fn exit_on_signals() -> io::Result<()> {
    let mut signals = Signals::new([SIGHUP, SIGINT, SIGQUIT, SIGTERM])?;
    thread::Builder::new().name("signals".to_string()).spawn(move || {
        if let Some(signal) = signals.forever().next() {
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
fn run_screens(terminal: &mut DefaultTerminal, scan: Scan) -> io::Result<Option<ScanReport>> {
    // The first poll starts to watch for size changes. One that came before it would go unnoticed.
    event::poll(Duration::ZERO)?;
    if show_progress(terminal, &scan)? == Outcome::Interrupted {
        scan.cancel();
        return Ok(None);
    }
    let mut browser = Browser::new(scan.finish());
    browse(terminal, &mut browser)?;
    Ok(Some(browser.into_report()))
}

fn show_progress(terminal: &mut DefaultTerminal, scan: &Scan) -> io::Result<Outcome> {
    let started = Instant::now();
    while !scan.wait(Duration::ZERO) {
        terminal.draw(|frame| view::draw_progress(frame, &scan.progress(), started.elapsed()))?;
        if matches!(next_input()?, Input::Action(Action::Quit)) {
            return Ok(Outcome::Interrupted);
        }
    }
    Ok(Outcome::Finished)
}

fn browse(terminal: &mut DefaultTerminal, browser: &mut Browser) -> io::Result<()> {
    terminal.draw(|frame| view::draw_browser(frame, browser))?;
    loop {
        match next_input()? {
            Input::Action(Action::Quit) => return Ok(()),
            Input::Action(Action::Select(movement)) => browser.select(movement),
            Input::Action(Action::Open) => browser.open_selected(),
            Input::Action(Action::Leave) => browser.leave_folder(),
            Input::Redraw => {}
            Input::Nothing => continue,
        }
        terminal.draw(|frame| view::draw_browser(frame, browser))?;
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
