mod browser;
mod cli;
mod format;
#[cfg(feature = "gui")]
mod gui;
mod json;
mod plain;
mod scan;
mod tree;
mod treemap;
mod ui;

use std::io::{self, ErrorKind, IsTerminal};
use std::process::ExitCode;

use cli::{Command, OutputMode, ScanRequest};
use ui::Outcome;

const EXIT_USAGE: u8 = 2;
const EXIT_INTERRUPTED: u8 = 130;
const NO_WINDOW: &str = "this build has no window. Install one that does with:
  cargo install --path . --features gui";

fn main() -> ExitCode {
    match cli::parse(std::env::args_os().skip(1)) {
        Ok(Command::Help) => {
            print!("{}", cli::HELP);
            ExitCode::SUCCESS
        }
        Ok(Command::Version) => {
            println!("atlas-disk {}", env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        Ok(Command::Scan(request)) => run(&request),
        Err(message) => {
            eprintln!("atlas-disk: {message}\nTry 'atlas-disk --help'.");
            ExitCode::from(EXIT_USAGE)
        }
    }
}

fn run(request: &ScanRequest) -> ExitCode {
    if request.output == OutputMode::Window && !cfg!(feature = "gui") {
        eprintln!("atlas-disk: {NO_WINDOW}");
        return ExitCode::FAILURE;
    }
    match scan_and_show(request) {
        Ok(Outcome::Finished) => ExitCode::SUCCESS,
        Ok(Outcome::Interrupted) => ExitCode::from(EXIT_INTERRUPTED),
        // The reader left early, as in `atlas-disk --plain | head`.
        Err(error) if error.kind() == ErrorKind::BrokenPipe => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("atlas-disk: {}: {error}", format::clean_name(request.target.root.as_os_str()));
            ExitCode::FAILURE
        }
    }
}

fn scan_and_show(request: &ScanRequest) -> io::Result<Outcome> {
    let scan = request.target.scan()?;
    match request.output {
        OutputMode::Automatic if io::stdout().is_terminal() => return ui::run(&request.target, scan),
        OutputMode::Automatic | OutputMode::Plain => plain::run(scan, request.folder_count)?,
        OutputMode::Json => {
            let report = plain::wait_for_report(scan)?;
            json::write_report(&report, request.folder_count, &mut io::stdout().lock())?;
        }
        #[cfg(feature = "gui")]
        OutputMode::Window => gui::run(&request.target, scan)?,
        #[cfg(not(feature = "gui"))]
        OutputMode::Window => return Err(io::Error::other(NO_WINDOW)),
    }
    Ok(Outcome::Finished)
}
