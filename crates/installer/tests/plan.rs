// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

use std::path::{Path, PathBuf};

use axl2_installer::plan::{self, InstallRequest};

fn layout(root: &Path) -> (PathBuf, PathBuf) {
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

fn archive_root(target: &Path) -> PathBuf {
    #[cfg(target_os = "macos")]
    {
        target
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_else(|| target.to_path_buf())
    }
    #[cfg(not(target_os = "macos"))]
    {
        target.to_path_buf()
    }
}

fn request(target: PathBuf, executable: PathBuf) -> InstallRequest {
    InstallRequest {
        target_dir: target,
        executable,
        channel: "stable".to_owned(),
        installer_kind: "axl2-installer".to_owned(),
    }
}

#[test]
fn plan_rejects_a_relative_target() {
    let error = plan::plan(
        &request(
            PathBuf::from("relative/dir"),
            PathBuf::from("relative/dir/axlauncher"),
        ),
        1,
    )
    .expect_err("relative");
    assert_eq!(error.kind(), std::io::ErrorKind::InvalidInput);
}

#[test]
fn plan_rejects_a_relative_executable() {
    let dir = tempfile::tempdir().expect("temp dir");
    let error = plan::plan(
        &request(dir.path().to_path_buf(), PathBuf::from("axlauncher")),
        1,
    )
    .expect_err("relative executable");
    assert_eq!(error.kind(), std::io::ErrorKind::InvalidInput);
}

#[test]
fn plan_rejects_an_executable_outside_the_target() {
    let dir = tempfile::tempdir().expect("temp dir");
    let other = tempfile::tempdir().expect("other temp dir");
    let (target, installed) = layout(dir.path());
    let (_, executable) = layout(other.path());
    std::fs::write(&installed, b"launcher").expect("installed executable");
    std::fs::write(&executable, b"launcher").expect("other executable");
    let error = plan::plan(&request(target, executable), 1).expect_err("executable outside target");
    assert_eq!(error.kind(), std::io::ErrorKind::InvalidInput);
}

#[test]
fn plan_rejects_an_existing_portable_archive() {
    let dir = tempfile::tempdir().expect("temp dir");
    let (target, executable) = layout(dir.path());
    std::fs::write(&executable, b"launcher").expect("executable");
    std::fs::create_dir_all(archive_root(&target).join(".axolotl")).expect("portable dir");
    let error = plan::plan(&request(target, executable), 1).expect_err("portable");
    assert_eq!(error.kind(), std::io::ErrorKind::InvalidInput);
}

#[test]
fn plan_rejects_a_foreign_axolotl_entry() {
    let dir = tempfile::tempdir().expect("temp dir");
    let (target, executable) = layout(dir.path());
    std::fs::write(&executable, b"launcher").expect("executable");
    std::fs::write(archive_root(&target).join(".axolotl"), b"not a directory")
        .expect("foreign entry");
    let error = plan::plan(&request(target, executable), 1).expect_err("foreign entry");
    assert_eq!(error.kind(), std::io::ErrorKind::InvalidInput);
}

#[test]
fn plan_publishes_the_marker_into_the_target() {
    let dir = tempfile::tempdir().expect("temp dir");
    let (target, executable) = layout(dir.path());
    std::fs::write(&executable, b"launcher").expect("executable");
    let plan = plan::plan(&request(target.clone(), executable), 1_800_000_000).expect("plan");
    let marker = plan.publish().expect("publish");

    assert_eq!(
        marker,
        axl2_installer::marker::InstallMarker::path_in(&target)
    );
    let value: serde_json::Value =
        serde_json::from_slice(&std::fs::read(marker).expect("read")).expect("json");
    assert_eq!(value["installer_kind"], "axl2-installer");
    assert!(!archive_root(&target).join(".axolotl").exists());
}

#[cfg(target_os = "macos")]
#[test]
fn macos_plan_uses_the_bundle_resources_directory() {
    let dir = tempfile::tempdir().expect("temp dir");
    let (bundle, executable) = layout(dir.path());
    std::fs::write(&executable, b"launcher").expect("executable");
    let plan = plan::plan(&request(bundle.clone(), executable), 1_800_000_000).expect("plan");
    let marker = plan.publish().expect("publish");

    assert_eq!(
        marker,
        bundle.join("Contents/Resources/.axolotl-install.json")
    );
}

#[cfg(target_os = "macos")]
#[test]
fn macos_plan_rejects_a_directory_that_is_not_a_bundle() {
    let dir = tempfile::tempdir().expect("temp dir");
    let target = dir.path().join("install");
    let executable = target.join("axlauncher");
    std::fs::create_dir_all(&target).expect("target");
    std::fs::write(&executable, b"launcher").expect("executable");
    let error = plan::plan(&request(target, executable), 1).expect_err("not a bundle");
    assert_eq!(error.kind(), std::io::ErrorKind::InvalidInput);
}

#[cfg(unix)]
#[test]
fn plan_resolves_a_symlinked_target_to_the_same_install() {
    let dir = tempfile::tempdir().expect("temp dir");
    let real = dir.path().join("real");
    std::fs::create_dir(&real).expect("real target");
    let (target, executable) = layout(&real);
    std::fs::write(&executable, b"launcher").expect("executable");
    let alias = dir.path().join("alias");
    std::os::unix::fs::symlink(&target, &alias).expect("target symlink");
    let plan = plan::plan(&request(alias, executable), 1_800_000_000).expect("plan");
    plan.publish().expect("publish");
}

#[cfg(unix)]
#[test]
fn plan_resolves_a_symlinked_executable_to_the_same_install() {
    let dir = tempfile::tempdir().expect("temp dir");
    let (target, executable) = layout(dir.path());
    std::fs::write(&executable, b"launcher").expect("executable");
    let alias = dir.path().join("axlauncher-link");
    std::os::unix::fs::symlink(&executable, &alias).expect("executable symlink");
    let plan = plan::plan(&request(target, alias), 1_800_000_000).expect("plan");
    plan.publish().expect("publish");
}
