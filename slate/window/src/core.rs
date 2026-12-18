// Copyright 2026 Herath M W I Herath. SPDX-License-Identifier: AGPL-3.0-or-later

//! Talks to the proved core, which runs as a separate program. One line goes to it, and one line comes back.

use std::ffi::OsStr;
use std::io::{BufRead, BufReader, Write};
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

/// The core is the file `slate-core`, in the same folder as this program.
pub fn path() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|own| Some(own.parent()?.join("slate-core")))
        .unwrap_or_else(|| PathBuf::from("slate-core"))
}

pub struct Core {
    program: Child,
    input: Option<ChildStdin>,
    output: BufReader<ChildStdout>,
}

impl Core {
    pub fn start(path: &Path) -> Result<Core, String> {
        let failed = |why: String| format!("The core did not start: {} ({why})", path.display());
        let mut program = Command::new(path)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .map_err(|error| failed(error.to_string()))?;
        match (program.stdin.take(), program.stdout.take()) {
            (Some(input), Some(output)) => Ok(Core {
                program,
                input: Some(input),
                output: BufReader::new(output),
            }),
            _ => Err(failed("no pipe to it".to_owned())),
        }
    }

    /// Sends one line, and returns the reply. An error here means that the core is gone.
    pub fn ask(&mut self, line: &[u8]) -> Result<String, String> {
        let gone = |_| "The core stopped early".to_owned();
        // The core reads the whole line before it writes, so neither side can wait for the other.
        let input = self.input.as_mut().ok_or("The core is closed")?;
        input.write_all(&[line, b"\n"].concat()).map_err(gone)?;
        let mut reply = Vec::new();
        self.output.read_until(b'\n', &mut reply).map_err(gone)?;
        match reply.pop() {
            Some(b'\n') => String::from_utf8(reply)
                .map_err(|_| "The core's reply was not readable".to_owned()),
            _ => Err("The core stopped early".to_owned()),
        }
    }
}

impl Drop for Core {
    fn drop(&mut self) {
        // It ends when its input does.
        self.input = None;
        let _ = self.program.wait();
    }
}

/// `\n` for a new line and `\\` for a backslash, as a command line wants it.
pub fn one_line(text: &[u8]) -> Vec<u8> {
    let mut line = Vec::with_capacity(text.len());
    for &byte in text {
        match byte {
            b'\n' => line.extend(b"\\n"),
            b'\\' => line.extend(b"\\\\"),
            _ => line.push(byte),
        }
    }
    line
}

pub fn many_lines(line: &str) -> String {
    let mut text = String::with_capacity(line.len());
    let mut letters = line.chars();
    while let Some(letter) = letters.next() {
        match letter {
            '\\' => text.push(if letters.next() == Some('n') { '\n' } else { '\\' }),
            _ => text.push(letter),
        }
    }
    text
}

/// A command with a file's path.
pub fn with_path(command: &str, path: &Path) -> Vec<u8> {
    let path: &OsStr = path.as_os_str();
    [command.as_bytes(), b" ", &one_line(path.as_bytes())].concat()
}

/// The core's error as a person would say it. It gives Linux's errors by number.
pub fn explain(reply: &str) -> String {
    let reason = reply.strip_prefix("error: ").unwrap_or(reply);
    let number = reason.strip_prefix("Linux refused, number ");
    match number.and_then(|number| number.parse().ok()) {
        Some(number) => {
            let error = std::io::Error::from_raw_os_error(number).to_string();
            error.split(" (os error").next().unwrap_or(&error).to_owned()
        }
        None => reason.to_owned(),
    }
}
