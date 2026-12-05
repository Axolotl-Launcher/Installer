// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

//! Proves the installer's output satisfies the launcher's P1 marker check.
//!
//! The probe compiles the launcher's own `install_marker.rs` from
//! `AXL_LAUNCHER_SRC` and calls its real `read_for_exe`. Nothing here mirrors
//! the parser: a change to the launcher's path rule, schema or size limit
//! fails this task when the two sides no longer agree.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use axl2_installer::marker::MAX_BYTES;
use axl2_installer::plan::{self, InstallRequest};

use crate::launcher::InstallMarker as LauncherMarker;

const INSTALLED_AT: u64 = 1_800_000_000;

pub fn run() -> anyhow::Result<()> {
    let scratch = tempfile::tempdir()?;
    let (target, executable) = layout(&scratch.path().join("install"))?;
    fs::write(&executable, b"launcher placeholder")?;

    anyhow::ensure!(
        LauncherMarker::read_for_exe(&executable)?.is_none(),
        "an unmarked executable must not satisfy P1"
    );

    let written = install(&target, &executable)?;
    anyhow::ensure!(
        fs::metadata(&written)?.len() <= MAX_BYTES,
        "the launcher rejects markers larger than {MAX_BYTES} bytes"
    );

    let expected = LauncherMarker::new(
        "stable".to_owned(),
        "axl2-installer".to_owned(),
        INSTALLED_AT,
    )?;
    anyhow::ensure!(
        LauncherMarker::read_for_exe(&executable)? == Some(expected),
        "the launcher did not read back the installer's marker for {}",
        executable.display()
    );
    check_size_bound(&written, &executable)?;
    anyhow::ensure!(
        !target.join(".axolotl").exists() && !scratch.path().join(".axolotl").exists(),
        "the installer created launcher-owned data under the install location"
    );

    let portable = tempfile::tempdir()?;
    refuses_a_portable_archive(&portable.path().join("install"))?;
    println!(
        "launcher-contract: P1 accepts {} as an installed launcher.",
        executable.display()
    );
    Ok(())
}

fn check_size_bound(marker_path: &Path, executable: &Path) -> anyhow::Result<()> {
    let expected = || {
        LauncherMarker::new(
            "stable".to_owned(),
            "axl2-installer".to_owned(),
            INSTALLED_AT,
        )
    };
    let mut bytes = serde_json::to_vec(&expected()?)?;
    bytes.resize(MAX_BYTES as usize, b' ');
    fs::write(marker_path, &bytes)?;
    anyhow::ensure!(
        LauncherMarker::read_for_exe(executable)? == Some(expected()?),
        "the launcher rejected a marker exactly at its {MAX_BYTES}-byte cap"
    );

    bytes.push(b' ');
    fs::write(marker_path, &bytes)?;
    let error = LauncherMarker::read_for_exe(executable).expect_err("oversized marker");
    anyhow::ensure!(
        error.kind() == io::ErrorKind::InvalidData,
        "the launcher accepted a marker over its {MAX_BYTES}-byte cap"
    );
    Ok(())
}

fn install(target: &Path, executable: &Path) -> anyhow::Result<PathBuf> {
    let request = InstallRequest {
        target_dir: target.to_path_buf(),
        executable: executable.to_path_buf(),
        channel: "stable".to_owned(),
        installer_kind: "axl2-installer".to_owned(),
    };
    Ok(plan::plan(&request, INSTALLED_AT)?.publish()?)
}

fn refuses_a_portable_archive(root: &Path) -> anyhow::Result<()> {
    let (target, executable) = layout(root)?;
    fs::write(&executable, b"launcher placeholder")?;
    let archive = portable_root(&target);
    fs::create_dir_all(archive.join(".axolotl"))?;
    let request = InstallRequest {
        target_dir: target,
        executable,
        channel: "stable".to_owned(),
        installer_kind: "axl2-installer".to_owned(),
    };
    anyhow::ensure!(
        plan::plan(&request, INSTALLED_AT).is_err(),
        "the installer accepted a target inside a portable archive"
    );
    Ok(())
}

fn layout(root: &Path) -> anyhow::Result<(PathBuf, PathBuf)> {
    #[cfg(target_os = "macos")]
    {
        let target = root.with_extension("app");
        let executable = target.join("Contents/MacOS/axlauncher");
        let parent = executable
            .parent()
            .ok_or_else(|| anyhow::anyhow!("the bundle executable has no parent"))?;
        fs::create_dir_all(parent)?;
        Ok((target, executable))
    }
    #[cfg(not(target_os = "macos"))]
    {
        fs::create_dir_all(root)?;
        Ok((root.to_path_buf(), root.join("axlauncher")))
    }
}

fn portable_root(target: &Path) -> PathBuf {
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
