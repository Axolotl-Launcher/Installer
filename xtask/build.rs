// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

//! Enables the launcher-contract probe when a launcher checkout is supplied.

use std::path::PathBuf;
use std::{env, fs};

/// The launcher's marker module, relative to an `AXL_LAUNCHER_SRC` checkout.
const MARKER_SOURCE: &str = "backend/contracts/install_marker/src/install_marker.rs";

fn main() {
    println!("cargo::rustc-check-cfg=cfg(launcher_contract)");
    println!("cargo::rerun-if-env-changed=AXL_LAUNCHER_SRC");

    let Some(root) = std::env::var_os("AXL_LAUNCHER_SRC").map(PathBuf::from) else {
        return;
    };
    let marker = root.join(MARKER_SOURCE);
    if !marker.is_file() {
        panic!(
            "AXL_LAUNCHER_SRC={} does not contain the launcher contract at {MARKER_SOURCE} \
             (expected {}); the launcher moved it, so update MARKER_SOURCE in xtask/build.rs \
             and the sparse-checkout pin in .github/workflows/ci.yml",
            root.display(),
            marker.display()
        );
    }
    println!("cargo::rerun-if-changed={}", marker.display());
    let source = marker.to_string_lossy().replace('\\', "/");
    let module =
        format!("#[path = \"{source}\"]\nmod source;\npub(crate) use source::InstallMarker;\n");
    let out = PathBuf::from(env::var_os("OUT_DIR").expect("cargo sets OUT_DIR"))
        .join("launcher_marker.rs");
    fs::write(out, module).expect("write the launcher module wrapper");
    println!("cargo::rustc-cfg=launcher_contract");
}
