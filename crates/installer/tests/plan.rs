// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

use std::path::PathBuf;

use axl2_installer::plan::{self, InstallRequest};

fn request(target: PathBuf) -> InstallRequest {
    InstallRequest {
        target_dir: target,
        channel: "stable".to_owned(),
        installer_kind: "axl2-installer".to_owned(),
    }
}

#[test]
fn plan_rejects_a_relative_target() {
    let error = plan::plan(&request(PathBuf::from("relative/dir")), 1).expect_err("relative");
    assert_eq!(error.kind(), std::io::ErrorKind::InvalidInput);
}

#[test]
fn plan_rejects_an_existing_portable_archive() {
    let dir = tempfile::tempdir().expect("temp dir");
    std::fs::create_dir(dir.path().join(".axolotl")).expect("portable dir");
    let error = plan::plan(&request(dir.path().to_path_buf()), 1).expect_err("portable");
    assert_eq!(error.kind(), std::io::ErrorKind::InvalidInput);
}

#[test]
fn plan_publishes_the_marker_into_the_target() {
    let dir = tempfile::tempdir().expect("temp dir");
    let plan = plan::plan(&request(dir.path().to_path_buf()), 1_800_000_000).expect("plan");
    let marker = plan.publish().expect("publish");

    assert_eq!(
        marker,
        axl2_installer::marker::InstallMarker::path_in(dir.path())
    );
    let value: serde_json::Value =
        serde_json::from_slice(&std::fs::read(marker).expect("read")).expect("json");
    assert_eq!(value["installer_kind"], "axl2-installer");
}
