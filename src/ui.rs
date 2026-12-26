//! The full screen interface: scan progress first, then the treemap.

mod keys;
mod screen;
mod stop_request;
mod view;

use std::io;
use std::panic;
use std::process;
use std::time::{Duration, Instant};

use ratatui::crossterm::cursor::Show;
use ratatui::crossterm::event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyEvent, MouseEvent};
use ratatui::crossterm::execute;
use ratatui::{DefaultTerminal, Frame};

use crate::plain;
use crate::scan::{Scan, Target};
use crate::source::{Session, Source};
use keys::Action;
use screen::{Request, Screen};

/// How long the program waits for a key before it checks the scan again.
const TICK: Duration = Duration::from_millis(100);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    Finished,
    /// The user left during the scan.
    Interrupted,
}

enum Input {
    Key(KeyEvent),
    Mouse(MouseEvent),
    /// Nothing to do, but the screen may have to be drawn again.
    Redraw,
    Nothing,
}

pub fn run(session: Session) -> io::Result<Outcome> {
    stop_request::on_request(restore_and_exit)?;
    let mut terminal = start_terminal()?;
    let result = run_screens(&mut terminal, session);
    restore_terminal()?;

    let Some(screen) = result? else { return Ok(Outcome::Interrupted) };
    plain::write_omissions(screen.browser.report(), &mut io::stderr())?;
    Ok(Outcome::Finished)
}

fn start_terminal() -> io::Result<DefaultTerminal> {
    let _screen = io::stdout().lock();
    let terminal = ratatui::try_init()?;
    // The library only restores what it changed itself.
    let restore_and_report = panic::take_hook();
    panic::set_hook(Box::new(move |info| {
        let _ = execute!(io::stdout(), DisableMouseCapture);
        restore_and_report(info);
    }));
    execute!(io::stdout(), EnableMouseCapture)?;
    Ok(terminal)
}

fn restore_terminal() -> io::Result<()> {
    execute!(io::stdout(), DisableMouseCapture)?;
    ratatui::try_restore()
}

/// Draws one frame. The lock keeps a signal from restoring the terminal halfway through.
fn draw(terminal: &mut DefaultTerminal, content: impl FnOnce(&mut Frame)) -> io::Result<()> {
    let _screen = io::stdout().lock();
    terminal.draw(content)?;
    Ok(())
}

/// Restores the terminal and ends the program when it is told to stop or its terminal is closed.
/// Runs in its own thread, because reading keys from a closed terminal never returns.
fn restore_and_exit(code: i32) -> ! {
    // Waits for a frame that is being drawn, and lets no other one start before the exit.
    let _screen = io::stdout().lock();
    // Fails when the terminal is gone, and then there is nothing to restore.
    let _ = restore_terminal();
    // Normally the dropped terminal does this, but `exit` drops nothing.
    let _ = execute!(io::stdout(), Show);
    process::exit(code);
}

/// Returns nothing when the user left before the scan was complete.
fn run_screens(terminal: &mut DefaultTerminal, session: Session) -> io::Result<Option<Screen>> {
    // The first poll starts to watch for size changes. One that came before it would go unnoticed.
    event::poll(Duration::ZERO)?;
    let report = match session.source {
        Source::Saved(saved) => saved.report,
        Source::Running(scan) => {
            if show_progress(terminal, &scan)? == Outcome::Interrupted {
                scan.cancel();
                return Ok(None);
            }
            scan.finish()
        }
    };
    let mut screen = Screen::new(report, session.filter);
    while browse(terminal, &mut screen)? == Request::Rescan {
        rescan(terminal, &session.target, &mut screen)?;
    }
    Ok(Some(screen))
}

/// Leaves a notice if the screen keeps showing the earlier scan.
fn rescan(terminal: &mut DefaultTerminal, target: &Target, screen: &mut Screen) -> io::Result<()> {
    let scan = match target.scan() {
        Ok(scan) => scan,
        Err(error) => {
            screen.notice = Some(format!("Could not scan again: {error}"));
            return Ok(());
        }
    };
    if show_progress(terminal, &scan)? == Outcome::Interrupted {
        scan.cancel();
        screen.notice = Some("Scan cancelled, this is the earlier one".to_string());
    } else {
        screen.replace_report(scan.finish());
    }
    Ok(())
}

fn show_progress(terminal: &mut DefaultTerminal, scan: &Scan) -> io::Result<Outcome> {
    let started = Instant::now();
    while !scan.wait(Duration::ZERO) {
        draw(terminal, |frame| view::draw_progress(frame, &scan.progress(), started.elapsed()))?;
        if let Input::Key(key) = next_input()?
            && keys::action_for(key) == Some(Action::Quit)
        {
            return Ok(Outcome::Interrupted);
        }
    }
    Ok(Outcome::Finished)
}

fn browse(terminal: &mut DefaultTerminal, screen: &mut Screen) -> io::Result<Request> {
    draw(terminal, |frame| view::draw_screen(frame, screen))?;
    loop {
        let action = match next_input()? {
            Input::Key(key) => screen.action_for(key),
            Input::Mouse(event) => keys::action_for_mouse(event),
            Input::Redraw => {
                draw(terminal, |frame| view::draw_screen(frame, screen))?;
                None
            }
            Input::Nothing => None,
        };
        let Some(action) = action else { continue };
        let area = terminal.get_frame().area();
        if let Some(request) = screen.apply(action, area) {
            return Ok(request);
        }
        draw(terminal, |frame| view::draw_screen(frame, screen))?;
    }
}

fn next_input() -> io::Result<Input> {
    if !event::poll(TICK)? {
        return Ok(Input::Nothing);
    }
    Ok(match event::read()? {
        Event::Key(key) => Input::Key(key),
        Event::Mouse(event) => Input::Mouse(event),
        Event::Resize(..) => Input::Redraw,
        _ => Input::Nothing,
    })
}
