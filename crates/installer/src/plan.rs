// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

//! Decides where an install goes and what blocks it before anything is written.

use std::io;
use std::path::{Path, PathBuf};

use crate::marker::InstallMarker;

/// What the user asked to install.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstallRequest {
    pub target_dir: PathBuf,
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
    if !request.target_dir.is_absolute() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "Install directory must be absolute.",
        ));
    }
    if request.target_dir.join(".axolotl").exists() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!(
                "{} already contains a portable archive.",
                request.target_dir.display()
            ),
        ));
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

/// The directory the current executable sits in.
pub fn current_install_dir(executable: &Path) -> io::Result<PathBuf> {
    executable
        .parent()
        .map(Path::to_path_buf)
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "Executable has no parent."))
}
