// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

//! Decides where an install goes and what blocks it before anything is written.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::marker::InstallMarker;

/// What the user asked to install.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstallRequest {
    /// Directory that receives the install.
    ///
    /// On Windows and Linux this is the directory holding the launcher
    /// executable. On macOS it is the `.app` bundle root.
    pub target_dir: PathBuf,
    /// The installed launcher executable whose marker the launcher will read.
    pub executable: PathBuf,
    pub channel: String,
    pub installer_kind: String,
}

/// The checked plan the UI shows before it runs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstallPlan {
    pub marker: InstallMarker,
    pub target_dir: PathBuf,
}

/// Rejects a target that already holds an unrelated launcher directory.
///
/// An existing `.axolotl/` belongs to a portable archive the launcher owns; the
/// installer must not write into it.
pub fn plan(request: &InstallRequest, installed_at: u64) -> io::Result<InstallPlan> {
    if !request.target_dir.is_absolute() || !request.executable.is_absolute() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "Install directory and executable must be absolute.",
        ));
    }
    let executable = canonical_executable(&request.executable)?;
    let install_dir = InstallMarker::install_dir_for_executable(&executable)?;
    let install_dir = canonical_directory(&install_dir)?;
    let target_dir = canonical_directory(&request.target_dir)?;
    if install_dir != target_dir {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!(
                "{} is not the install directory of {}.",
                request.target_dir.display(),
                request.executable.display()
            ),
        ));
    }
    for directory in portable_archive_roots(&target_dir) {
        if entry_exists(&directory.join(".axolotl"))? {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!(
                    "{} already contains a portable archive.",
                    directory.display()
                ),
            ));
        }
    }
    let marker = InstallMarker::new(&request.channel, &request.installer_kind, installed_at)?;
    Ok(InstallPlan {
        marker,
        target_dir: request.target_dir.clone(),
    })
}

impl InstallPlan {
    /// Publishes the marker once the executable has been copied into place.
    pub fn publish(&self) -> io::Result<PathBuf> {
        self.marker.write_to(&self.target_dir)
    }
}

fn portable_archive_roots(target_dir: &Path) -> Vec<PathBuf> {
    #[cfg(target_os = "macos")]
    {
        let mut roots = vec![target_dir.to_path_buf()];
        if let Some(parent) = target_dir.parent() {
            roots.push(parent.to_path_buf());
        }
        roots
    }
    #[cfg(not(target_os = "macos"))]
    {
        vec![target_dir.to_path_buf()]
    }
}

fn entry_exists(path: &Path) -> io::Result<bool> {
    match fs::symlink_metadata(path) {
        Ok(_) => Ok(true),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(error),
    }
}

fn canonical_executable(executable: &Path) -> io::Result<PathBuf> {
    let metadata =
        fs::metadata(executable).map_err(|error| invalid_executable(executable, error))?;
    if !metadata.is_file() {
        return Err(invalid_executable(executable, "it is not a file"));
    }
    fs::canonicalize(executable).map_err(|error| invalid_executable(executable, error))
}

fn invalid_executable(executable: &Path, reason: impl std::fmt::Display) -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidInput,
        format!(
            "{} is not an existing launcher executable: {reason}.",
            executable.display()
        ),
    )
}

fn canonical_directory(directory: &Path) -> io::Result<PathBuf> {
    fs::canonicalize(directory).map_err(|error| {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            format!(
                "{} is not a usable install directory: {error}.",
                directory.display()
            ),
        )
    })
}
