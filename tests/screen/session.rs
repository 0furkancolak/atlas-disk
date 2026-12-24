//! The program running in a pseudo terminal.

use std::fs::{File, OpenOptions};
use std::io::{Read, Write};
use std::path::Path;
use std::process::{Child, Command, ExitStatus};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::thread;
use std::time::{Duration, Instant};

use rustix::process::{Pid, Signal, kill_process};
use rustix::pty::{OpenptFlags, grantpt, openpt, ptsname, unlockpt};
use rustix::termios::{Winsize, tcsetwinsize};

const TIMEOUT: Duration = Duration::from_secs(20);

pub struct Session {
    child: Child,
    terminal: File,
    chunks: Receiver<Vec<u8>>,
    output: Vec<u8>,
    /// Output before this position was already matched by `wait_for`.
    matched: usize,
}

impl Session {
    pub fn start(folder: &Path) -> Self {
        let controller = openpt(OpenptFlags::RDWR | OpenptFlags::NOCTTY).unwrap();
        grantpt(&controller).unwrap();
        unlockpt(&controller).unwrap();
        let name = ptsname(&controller, Vec::new()).unwrap().into_string().unwrap();
        let program_side = OpenOptions::new().read(true).write(true).open(name).unwrap();
        let terminal = File::from(controller);
        set_size(&program_side, 100, 30);

        let child = Command::new(env!("CARGO_BIN_EXE_atlas-disk"))
            .arg(folder)
            .env("TERM", "xterm-256color")
            .stdin(program_side.try_clone().unwrap())
            .stdout(program_side.try_clone().unwrap())
            .stderr(program_side)
            .spawn()
            .unwrap();
        let chunks = read_in_background(terminal.try_clone().unwrap());
        Self { child, terminal, chunks, output: Vec::new(), matched: 0 }
    }

    /// Waits until the program writes `text`, looking only at output after the previous match.
    pub fn wait_for(&mut self, text: &str) {
        let deadline = Instant::now() + TIMEOUT;
        loop {
            let unmatched = &self.output[self.matched..];
            if let Some(start) = unmatched.windows(text.len()).position(|window| window == text.as_bytes()) {
                self.matched += start + text.len();
                return;
            }
            let left = deadline.saturating_duration_since(Instant::now());
            match self.chunks.recv_timeout(left) {
                Ok(chunk) => self.output.extend(chunk),
                Err(error) => {
                    panic!("{text:?} did not appear ({error}) in {:?}", String::from_utf8_lossy(unmatched))
                }
            }
        }
    }

    pub fn send(&mut self, keys: &str) {
        self.terminal.write_all(keys.as_bytes()).unwrap();
    }

    pub fn signal(&self, signal: Signal) {
        kill_process(Pid::from_child(&self.child), signal).unwrap();
    }

    pub fn resize(&self, columns: u16, rows: u16) {
        set_size(&self.terminal, columns, rows);
    }

    /// Waits for the program to end and returns its exit code and everything it wrote.
    pub fn finish(mut self) -> (Option<i32>, String) {
        let deadline = Instant::now() + TIMEOUT;
        let status = self.wait_for_exit(deadline);
        // The reader stops once the program side of the terminal is closed.
        loop {
            match self.chunks.recv_timeout(deadline.saturating_duration_since(Instant::now())) {
                Ok(chunk) => self.output.extend(chunk),
                Err(RecvTimeoutError::Disconnected) => break,
                Err(RecvTimeoutError::Timeout) => panic!("the terminal was not closed"),
            }
        }
        (status.code(), String::from_utf8_lossy(&self.output).into_owned())
    }

    fn wait_for_exit(&mut self, deadline: Instant) -> ExitStatus {
        while Instant::now() < deadline {
            if let Some(status) = self.child.try_wait().unwrap() {
                return status;
            }
            thread::sleep(Duration::from_millis(10));
        }
        panic!("the program did not end");
    }
}

impl Drop for Session {
    /// Leaves no process behind when a test fails. Harmless when the program has already ended.
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn set_size(terminal: &File, columns: u16, rows: u16) {
    let size = Winsize { ws_col: columns, ws_row: rows, ws_xpixel: 0, ws_ypixel: 0 };
    tcsetwinsize(terminal, size).unwrap();
}

fn read_in_background(mut terminal: File) -> Receiver<Vec<u8>> {
    let (sender, chunks) = mpsc::channel();
    thread::spawn(move || {
        let mut buffer = [0; 4096];
        while let Ok(length @ 1..) = terminal.read(&mut buffer) {
            if sender.send(buffer[..length].to_vec()).is_err() {
                break;
            }
        }
    });
    chunks
}
