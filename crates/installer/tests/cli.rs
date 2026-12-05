// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

use std::path::{Path, PathBuf};
use std::process::Command;

fn install_layout(root: &Path) -> (PathBuf, PathBuf) {
    #[cfg(target_os = "macos")]
    {
        let target = root.join("AXLauncher.app");
        let executable = target.join("Contents/MacOS/axlauncher");
        std::fs::create_dir_all(executable.parent().expect("executable parent"))
            .expect("bundle directory");
        (target, executable)
    }
    #[cfg(not(target_os = "macos"))]
    {
        (root.to_path_buf(), root.join("axlauncher"))
    }
}

#[test]
fn headless_install_writes_the_injected_marker() {
    let root = tempfile::tempdir().expect("temp dir");
    let (target, executable) = install_layout(root.path());
    std::fs::write(&executable, b"launcher").expect("executable");
    let status = Command::new(env!("CARGO_BIN_EXE_axl2-installer"))
        .args([
            "--install-target",
            target.to_str().expect("target"),
            "--executable",
            executable.to_str().expect("executable"),
            "--channel",
            "beta",
            "--installer-kind",
            "fixture",
            "--installed-at",
            "1800000000",
        ])
        .status()
        .expect("run installer");
    assert!(status.success());

    let marker = axl2_installer::marker::InstallMarker::path_in(&target);
    let value: serde_json::Value =
        serde_json::from_slice(&std::fs::read(marker).expect("read marker")).expect("json");
    assert_eq!(value["channel"], "beta");
    assert_eq!(value["installer_kind"], "fixture");
    assert_eq!(value["installed_at"], 1_800_000_000);
    assert!(!root.path().join(".axolotl").exists());
}

#[test]
fn headless_install_refuses_a_portable_archive() {
    let root = tempfile::tempdir().expect("temp dir");
    let (target, executable) = install_layout(root.path());
    std::fs::write(&executable, b"launcher").expect("executable");
    std::fs::create_dir(root.path().join(".axolotl")).expect("portable archive");

    let output = Command::new(env!("CARGO_BIN_EXE_axl2-installer"))
        .args([
            "--install-target",
            target.to_str().expect("target"),
            "--executable",
            executable.to_str().expect("executable"),
            "--installed-at",
            "1800000000",
        ])
        .output()
        .expect("run installer");
    assert!(!output.status.success());
    assert!(!axl2_installer::marker::InstallMarker::path_in(&target).exists());
}

#[test]
fn headless_install_rejects_a_missing_executable() {
    let root = tempfile::tempdir().expect("temp dir");
    let (target, executable) = install_layout(root.path());
    let output = Command::new(env!("CARGO_BIN_EXE_axl2-installer"))
        .args([
            "--install-target",
            target.to_str().expect("target"),
            "--executable",
            executable.to_str().expect("executable"),
            "--installed-at",
            "1800000000",
        ])
        .output()
        .expect("run installer");
    assert!(!output.status.success());
    assert!(!axl2_installer::marker::InstallMarker::path_in(&target).exists());
}
