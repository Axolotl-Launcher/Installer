// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

//! Developer and CI tasks for the installer workspace.

use axl2_installer::marker::FILE_NAME;

#[cfg(launcher_contract)]
mod contract;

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
