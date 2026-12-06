// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

//! Developer and CI tasks for the installer workspace.

#[cfg(launcher_contract)]
use std::fs;
#[cfg(launcher_contract)]
use std::io;
#[cfg(launcher_contract)]
use std::path::Path;

use axl2_installer::marker::FILE_NAME;

#[cfg(launcher_contract)]
mod contract;

/// The writer half of the launcher's marker helper, which the read path does
/// not use. Keeping the name lets the launcher source compile unchanged.
#[cfg(launcher_contract)]
pub(crate) struct AtomicFile(tempfile::NamedTempFile);

#[cfg(launcher_contract)]
impl AtomicFile {
    pub(crate) fn new(destination: &Path) -> io::Result<Self> {
        let parent = destination
            .parent()
            .filter(|path| !path.as_os_str().is_empty());
        let parent = parent.unwrap_or_else(|| Path::new("."));
        fs::create_dir_all(parent)?;
        tempfile::NamedTempFile::new_in(parent).map(Self)
    }

    pub(crate) fn file(&mut self) -> &mut fs::File {
        self.0.as_file_mut()
    }

    pub(crate) fn commit(self, destination: &Path) -> io::Result<()> {
        self.0
            .persist(destination)
            .map(|_| ())
            .map_err(|error| error.error)
    }
}

#[cfg(launcher_contract)]
#[allow(dead_code, reason = "the contract only calls the launcher's read path")]
mod launcher {
    include!(concat!(env!("OUT_DIR"), "/launcher_marker.rs"));
}

fn main() -> anyhow::Result<()> {
    match std::env::args().nth(1).as_deref() {
        Some("launcher-contract") => launcher_contract(),
        Some(other) => anyhow::bail!("Unknown task {other}. Expected launcher-contract."),
        None => {
            println!("Usage: cargo run -p axl2_xtask -- launcher-contract");
            println!("The contract installs a scratch launcher and writes {FILE_NAME}.");
            Ok(())
        }
    }
}

#[cfg(launcher_contract)]
fn launcher_contract() -> anyhow::Result<()> {
    contract::run()
}

#[cfg(not(launcher_contract))]
fn launcher_contract() -> anyhow::Result<()> {
    anyhow::bail!(
        "launcher-contract needs AXL_LAUNCHER_SRC to point at an Axolotl Launcher checkout."
    )
}
