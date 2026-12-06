// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

//! Enables the launcher-contract probe when a launcher checkout is supplied.

use std::path::PathBuf;
use std::{env, fs};

fn main() {
    println!("cargo::rustc-check-cfg=cfg(launcher_contract)");
    println!("cargo::rerun-if-env-changed=AXL_LAUNCHER_SRC");

    let Some(root) = std::env::var_os("AXL_LAUNCHER_SRC").map(PathBuf::from) else {
        return;
    };
    let marker = root.join("backend/owners/storage/src/install_marker.rs");
    if marker.is_file() {
        println!("cargo::rerun-if-changed={}", marker.display());
        let source = marker.to_string_lossy().replace('\\', "/");
        let module =
            format!("#[path = \"{source}\"]\nmod source;\npub(crate) use source::InstallMarker;\n");
        let out = PathBuf::from(env::var_os("OUT_DIR").expect("cargo sets OUT_DIR"))
            .join("launcher_marker.rs");
        fs::write(out, module).expect("write the launcher module wrapper");
        println!("cargo::rustc-cfg=launcher_contract");
    } else {
        println!(
            "cargo::warning=AXL_LAUNCHER_SRC does not contain backend/owners/storage/src/install_marker.rs"
        );
    }
}
