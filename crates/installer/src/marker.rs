// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

//! Writes the `.axolotl-install.json` marker the launcher's startup cascade reads.
//!
//! `Project-Sundial` resolves its data root with this file: a launcher started
//! from its own directory is only treated as installed when the marker (or an
//! OS registration) says so. The schema here must stay byte-compatible with
//! `backend/contracts/install_marker/src/install_marker.rs` in that repository.

use std::fs;
use std::io::{self, Write as _};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// File name read by the launcher, next to the executable (or in the macOS bundle).
pub const FILE_NAME: &str = ".axolotl-install.json";
/// Schema version understood by the launcher.
pub const SCHEMA_VERSION: u32 = 1;
/// The launcher rejects a marker larger than this.
pub const MAX_BYTES: u64 = 4096;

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
    /// On Windows and Linux `directory` is the installed executable's
    /// directory. On macOS it is the `.app` bundle the launcher lives in, and
    /// the marker goes to `Contents/Resources`, matching the launcher.
    pub fn path_in(directory: &Path) -> PathBuf {
        #[cfg(target_os = "macos")]
        let directory = directory.join("Contents/Resources");
        directory.join(FILE_NAME)
    }

    /// Returns the install directory the launcher will resolve `executable` in.
    ///
    /// On Windows and Linux this is the executable's parent. On macOS the
    /// executable must be `Contents/MacOS/<name>` inside a `.app` bundle, and
    /// the bundle root is returned. A launcher outside that shape has no
    /// marker the launcher would ever read, so the installer refuses it.
    pub fn install_dir_for_executable(executable: &Path) -> io::Result<PathBuf> {
        #[cfg(target_os = "macos")]
        {
            application_bundle(executable)
                .map(Path::to_path_buf)
                .ok_or_else(missing_bundle)
        }
        #[cfg(not(target_os = "macos"))]
        {
            executable
                .parent()
                .filter(|directory| !directory.as_os_str().is_empty())
                .map(Path::to_path_buf)
                .ok_or_else(missing_install_dir)
        }
    }

    /// Writes the marker atomically, so a crash never leaves a half-written file.
    pub fn write_to(&self, directory: &Path) -> io::Result<PathBuf> {
        self.verify()?;
        let path = Self::path_in(directory);
        // On macOS the marker lives two levels down inside the app bundle.
        let parent = path.parent().unwrap_or(directory);
        fs::create_dir_all(parent)?;
        let bytes = serde_json::to_vec(self)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
        if bytes.len() as u64 > MAX_BYTES {
            return Err(invalid());
        }
        let mut pending = tempfile::NamedTempFile::new_in(parent)?;
        pending.write_all(&bytes)?;
        pending.as_file().sync_all()?;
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

#[cfg(target_os = "macos")]
fn missing_bundle() -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidInput,
        "A macOS launcher executable must live in Contents/MacOS inside a .app bundle.",
    )
}

#[cfg(not(target_os = "macos"))]
fn missing_install_dir() -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidInput,
        "The launcher executable has no install directory.",
    )
}

#[cfg(target_os = "macos")]
fn application_bundle(executable: &Path) -> Option<&Path> {
    let directory = executable.parent()?;
    let contents = directory.parent()?;
    let bundle = contents.parent()?;
    (directory.ends_with("MacOS")
        && contents.ends_with("Contents")
        && bundle
            .extension()
            .is_some_and(|extension| extension == "app"))
    .then_some(bundle)
}

/// Unix seconds, clamped to the valid range.
pub fn now_seconds() -> io::Result<u64> {
    let seconds = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(io::Error::other)?
        .as_secs();
    Ok(seconds.max(1))
}
