mod cli;
mod format;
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
    match scan_and_show(request) {
        Ok(Outcome::Finished) => ExitCode::SUCCESS,
        Ok(Outcome::Interrupted) => ExitCode::from(EXIT_INTERRUPTED),
        // The reader left early, as in `atlas-disk --plain | head`.
        Err(error) if error.kind() == ErrorKind::BrokenPipe => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("atlas-disk: {}: {error}", format::clean_name(request.root.as_os_str()));
            ExitCode::FAILURE
        }
    }
}

fn scan_and_show(request: &ScanRequest) -> io::Result<Outcome> {
    let scan = scan::start(&request.root, request.filesystems)?;
    if request.output == OutputMode::Plain || !io::stdout().is_terminal() {
        plain::run(scan, request.folder_count)?;
        return Ok(Outcome::Finished);
    }
    ui::run(scan)
}
