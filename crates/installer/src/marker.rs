// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

//! Writes the `.axolotl-install.json` marker the launcher's startup cascade reads.
//!
//! `Project-Sundial` resolves its data root with this file: a launcher started
//! from its own directory is only treated as installed when the marker (or an
//! OS registration) says so. The schema here must stay byte-compatible with
//! `backend/owners/storage/src/install_marker.rs` in that repository.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// File name read by the launcher, next to the executable (or in the macOS bundle).
pub const FILE_NAME: &str = ".axolotl-install.json";
/// Schema version understood by the launcher.
pub const SCHEMA_VERSION: u32 = 1;

/// Installation metadata published after the executable is in place.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InstallMarker {
    schema_version: u32,
    channel: String,
    installer_kind: String,
    installed_at: u64,
}

impl InstallMarker {
    /// Builds a marker for `channel`/`installer_kind` stamped at Unix seconds.
    pub fn new(channel: &str, installer_kind: &str, installed_at: u64) -> io::Result<Self> {
        let marker = Self {
            schema_version: SCHEMA_VERSION,
            channel: channel.to_owned(),
            installer_kind: installer_kind.to_owned(),
            installed_at,
        };
        marker.verify()?;
        Ok(marker)
    }

    /// Returns the marker path for an install directory.
    ///
    /// Windows and Linux keep it beside the executable; on macOS the launcher
    /// reads it from the bundle's `Contents/Resources`.
    pub fn path_in(directory: &Path) -> PathBuf {
        #[cfg(target_os = "macos")]
        let directory = directory.join("Contents/Resources");
        directory.join(FILE_NAME)
    }

    /// Writes the marker atomically, so a crash never leaves a half-written file.
    pub fn write_to(&self, directory: &Path) -> io::Result<PathBuf> {
        self.verify()?;
        let path = Self::path_in(directory);
        // On macOS the marker lives two levels down inside the app bundle.
        let parent = path.parent().unwrap_or(directory);
        fs::create_dir_all(parent)?;
        let pending = tempfile::NamedTempFile::new_in(parent)?;
        serde_json::to_writer(pending.as_file(), self)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
        match pending.persist(&path) {
            Ok(_) => Ok(path),
            Err(error) => Err(error.error),
        }
    }

    /// Rejects anything the launcher would refuse to read.
    pub fn verify(&self) -> io::Result<()> {
        let valid = self.schema_version == SCHEMA_VERSION
            && valid_token(&self.channel)
            && valid_token(&self.installer_kind)
            && self.installed_at > 0;
        if valid { Ok(()) } else { Err(invalid()) }
    }
}

fn valid_token(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 64
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.'))
}

fn invalid() -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidData,
        "Invalid Axolotl installation marker.",
    )
}

/// Unix seconds, clamped to the valid range.
pub fn now_seconds() -> io::Result<u64> {
    let seconds = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(io::Error::other)?
        .as_secs();
    Ok(seconds.max(1))
}
