//! Notices when the system asks the program to end, or when its terminal is closed.

use std::io;

/// Runs `end` in a thread of its own with the exit code that belongs to the request.
#[cfg(unix)]
pub fn on_request(end: fn(i32) -> !) -> io::Result<()> {
    use signal_hook::consts::{SIGHUP, SIGINT, SIGQUIT, SIGTERM};
    use signal_hook::iterator::Signals;

    /// Shells report a program that a signal ended as 128 plus the signal number.
    const SIGNAL_EXIT_BASE: i32 = 128;

    let mut signals = Signals::new([SIGHUP, SIGINT, SIGQUIT, SIGTERM])?;
    std::thread::Builder::new().name("signals".to_string()).spawn(move || {
        if let Some(signal) = signals.forever().next() {
            end(SIGNAL_EXIT_BASE + signal);
        }
    })?;
    Ok(())
}

/// Runs `end` in a thread of its own after Ctrl+Break and when the console is closed.
#[cfg(windows)]
pub fn on_request(end: fn(i32) -> !) -> io::Result<()> {
    use std::sync::OnceLock;

    use windows_sys::Win32::Foundation::STATUS_CONTROL_C_EXIT;
    use windows_sys::Win32::System::Console::SetConsoleCtrlHandler;
    use windows_sys::core::BOOL;

    static END: OnceLock<fn(i32) -> !> = OnceLock::new();

    /// The system calls this in a thread of its own.
    unsafe extern "system" fn handle(_event: u32) -> BOOL {
        match END.get() {
            // The code with which programs end that do not handle the request themselves.
            Some(end) => end(STATUS_CONTROL_C_EXIT),
            None => 0,
        }
    }

    END.get_or_init(|| end);
    // SAFETY: the function has the signature the system expects and exists as long as the program.
    if unsafe { SetConsoleCtrlHandler(Some(handle), 1) } == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}
