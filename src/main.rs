mod browser;
mod cleanup;
mod cli;
mod compare;
mod csv;
mod date;
#[cfg(feature = "gui")]
mod disks;
mod duplicates;
mod filetype;
mod filter;
mod format;
#[cfg(feature = "gui")]
mod gui;
mod insight;
mod json;
mod launch;
mod mcp;
mod new_file;
mod plain;
mod scan;
mod search;
mod snapshot;
mod source;
#[cfg(feature = "gui")]
mod sunburst;
#[cfg(feature = "gui")]
mod trash;
mod tree;
mod treemap;
mod ui;
#[cfg(feature = "gui")]
mod update;

use std::io::{self, ErrorKind, IsTerminal};
use std::path::Path;
use std::process::ExitCode;

use cli::{Command, OutputMode, ScanRequest};
use snapshot::Snapshot;
use source::{Session, Source};
use ui::Outcome;

const EXIT_USAGE: u8 = 2;
const EXIT_INTERRUPTED: u8 = 130;
const NO_WINDOW: &str = "this build has no window. Install one that does with:
  cargo install --path . --features gui";

fn main() -> ExitCode {
    let program = std::env::current_exe().ok();
    match cli::parse(launch::arguments(program.as_deref(), std::env::args_os().skip(1))) {
        Ok(Command::Help) => {
            print!("{}", cli::HELP);
            ExitCode::SUCCESS
        }
        Ok(Command::Version) => {
            println!("atlas-disk {}", env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        Ok(Command::Mcp) => exit_code(mcp::serve(io::stdin().lock(), io::stdout().lock())),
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
        Ok(Outcome::Interrupted) => ExitCode::from(EXIT_INTERRUPTED),
        outcome => exit_code(outcome.map(|_| ())),
    }
}

fn exit_code(result: io::Result<()>) -> ExitCode {
    match result {
        Ok(()) => ExitCode::SUCCESS,
        // The reader left early, as in `atlas-disk --plain | head`.
        Err(error) if error.kind() == ErrorKind::BrokenPipe => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("atlas-disk: {error}");
            ExitCode::FAILURE
        }
    }
}

fn scan_and_show(request: &ScanRequest) -> io::Result<Outcome> {
    let earlier = request.files.compare.as_deref().map(open_saved).transpose()?;
    #[cfg(feature = "gui")]
    if request.start == cli::Start::AfterChoosing {
        gui::run(gui::Content::NotChosen(request.filter), earlier)?;
        return Ok(Outcome::Finished);
    }
    let session = start(request)?;
    match request.output {
        OutputMode::Automatic if io::stdout().is_terminal() => return ui::run(session),
        #[cfg(feature = "gui")]
        OutputMode::Window => gui::run(gui::Content::Scan(session), earlier)?,
        #[cfg(not(feature = "gui"))]
        OutputMode::Window => return Err(io::Error::other(NO_WINDOW)),
        OutputMode::Automatic | OutputMode::Plain | OutputMode::Json | OutputMode::Csv => {
            print(request, session, earlier)?;
        }
    }
    Ok(Outcome::Finished)
}

fn start(request: &ScanRequest) -> io::Result<Session> {
    let (target, source) = match &request.files.open {
        Some(path) => {
            let saved = open_saved(path)?;
            (saved.target.clone(), Source::Saved(Box::new(saved)))
        }
        None => (request.target.clone(), scan(request)?),
    };
    Ok(Session { target, source, filter: request.filter })
}

fn scan(request: &ScanRequest) -> io::Result<Source> {
    let scan = request.target.scan().map_err(|error| about(&request.target.root, &error))?;
    Ok(Source::Running(scan))
}

fn open_saved(path: &Path) -> io::Result<Snapshot> {
    snapshot::open(path).map_err(|error| about(path, &error))
}

fn about(path: &Path, error: &io::Error) -> io::Error {
    io::Error::new(error.kind(), format!("{}: {error}", format::clean_name(path.as_os_str())))
}

fn print(request: &ScanRequest, session: Session, earlier: Option<Snapshot>) -> io::Result<()> {
    let mut report = plain::wait_for_report(session.source)?;
    if let Some(path) = &request.files.save {
        // The whole scan, so that any filter can be used after opening it.
        snapshot::save(path, &session.target, &report, date::now()).map_err(|error| about(path, &error))?;
        eprintln!("Saved the scan to {}", format::clean_name(path.as_os_str()));
    }
    if session.filter.is_active() {
        report = session.filter.apply(&report, date::now());
    }
    match (request.output, earlier) {
        (OutputMode::Json, _) => json::write_report(&report, request.folder_count, &mut io::stdout().lock()),
        (OutputMode::Csv, _) => csv::write_report(&report, &mut io::BufWriter::new(io::stdout().lock())),
        (_, Some(mut earlier)) => {
            if session.filter.is_active() {
                earlier.report = session.filter.apply(&earlier.report, date::now());
            }
            plain::run_comparison(&earlier, &report, request.folder_count)
        }
        (_, None) => plain::run(&report, request.topic, request.folder_count),
    }
}
