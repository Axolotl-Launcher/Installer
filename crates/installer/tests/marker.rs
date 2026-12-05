// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

use axl2_installer::marker::{FILE_NAME, InstallMarker, MAX_BYTES, SCHEMA_VERSION};

#[test]
fn marker_matches_the_schema_the_launcher_reads() {
    let marker =
        InstallMarker::new("stable", "axl2-installer", 1_800_000_000).expect("valid marker");
    let json = serde_json::to_string(&marker).expect("serialize");
    assert_eq!(
        json,
        format!(
            "{{\"schema_version\":{SCHEMA_VERSION},\"channel\":\"stable\",\
             \"installer_kind\":\"axl2-installer\",\"installed_at\":1800000000}}"
        )
    );
}

#[test]
fn marker_round_trips_through_a_file() {
    let dir = tempfile::tempdir().expect("temp dir");
    let marker = InstallMarker::new("beta", "axl2-installer", 42).expect("valid marker");
    let path = marker.write_to(dir.path()).expect("write marker");

    assert_eq!(path, InstallMarker::path_in(dir.path()));
    assert_eq!(
        path.file_name().and_then(|name| name.to_str()),
        Some(FILE_NAME)
    );
    let bytes = std::fs::read(&path).expect("read marker");
    let parsed: serde_json::Value = serde_json::from_slice(&bytes).expect("parse marker");
    assert_eq!(parsed["schema_version"], SCHEMA_VERSION);
    assert_eq!(parsed["channel"], "beta");
}

#[test]
fn marker_rejects_tokens_the_launcher_would_refuse() {
    assert!(InstallMarker::new("", "axl2-installer", 1).is_err());
    assert!(InstallMarker::new("stable", "bad kind", 1).is_err());
    assert!(InstallMarker::new("stable", "axl2-installer", 0).is_err());
    assert!(InstallMarker::new(&"a".repeat(65), "axl2-installer", 1).is_err());
}

#[test]
fn marker_stays_below_the_launcher_size_cap() {
    let marker =
        InstallMarker::new(&"a".repeat(64), &"b".repeat(64), u64::MAX).expect("valid marker");
    let bytes = serde_json::to_vec(&marker).expect("serialize");
    assert_eq!(MAX_BYTES, 4096);
    assert!(bytes.len() as u64 <= MAX_BYTES);
}

#[cfg(target_os = "macos")]
#[test]
fn marker_lives_in_the_bundle_resources() {
    let dir = tempfile::tempdir().expect("temp dir");
    let bundle = dir.path().join("AXLauncher.app");
    let executable = bundle.join("Contents/MacOS/axlauncher");
    std::fs::create_dir_all(executable.parent().expect("executable parent"))
        .expect("bundle directory");
    std::fs::write(&executable, b"launcher").expect("executable");

    assert_eq!(
        InstallMarker::install_dir_for_executable(&executable).expect("bundle"),
        bundle
    );
    let marker = InstallMarker::new("stable", "axl2-installer", 42).expect("valid marker");
    let path = marker.write_to(&bundle).expect("write marker");
    assert_eq!(path, bundle.join("Contents/Resources").join(FILE_NAME));
}

#[cfg(target_os = "macos")]
#[test]
fn a_macos_executable_outside_a_bundle_is_refused() {
    let error =
        InstallMarker::install_dir_for_executable(std::path::Path::new("/Applications/axlauncher"))
            .expect_err("not a bundle");
    assert_eq!(error.kind(), std::io::ErrorKind::InvalidInput);
}
