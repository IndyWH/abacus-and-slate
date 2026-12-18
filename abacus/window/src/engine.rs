// Copyright 2026 Herath M W I Herath. SPDX-License-Identifier: AGPL-3.0-or-later

//! Runs the proved engine as a separate program.

use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// The engine is the file `abacus-engine`, in the same folder as this program.
pub fn path() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|own| Some(own.parent()?.join("abacus-engine")))
        .unwrap_or_else(|| PathBuf::from("abacus-engine"))
}

/// Sends one line, and returns the engine's reply. An error here is about running it, not about arithmetic.
pub fn ask(engine: &Path, line: &str) -> Result<String, String> {
    let failed = |what: &str| format!("{what}: {}", engine.display());

    let mut child = Command::new(engine)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|error| failed(&format!("The engine did not start ({error})")))?;

    // The engine reads the whole line before it writes, so neither side can wait for the other.
    let sent = child
        .stdin
        .take()
        .map(|mut input| input.write_all(format!("{line}\n").as_bytes()));
    let mut reply = String::new();
    let got = child
        .stdout
        .take()
        .map(|mut output| output.read_to_string(&mut reply));
    let status = child.wait();

    let went_well = matches!(sent, Some(Ok(())))
        && matches!(got, Some(Ok(_)))
        && status.is_ok_and(|status| status.success());
    match reply.strip_suffix('\n') {
        Some(answer) if went_well => Ok(answer.to_owned()),
        _ => Err(failed("The engine stopped early")),
    }
}
