// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

//! Entry point for the Axolotl Launcher installer.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use axl2_installer::marker::{self, InstallMarker};
use axl2_installer::plan::{self, InstallRequest};

mod ui;

use slint::ComponentHandle as _;
use ui::AppWindow;

const INSTALL_TARGET_ENV: &str = "AXL2_INSTALL_TARGET";
const INSTALL_EXECUTABLE_ENV: &str = "AXL2_INSTALL_EXECUTABLE";

fn main() -> anyhow::Result<()> {
    let arguments: Vec<OsString> = std::env::args_os().skip(1).collect();
    if arguments.is_empty() {
        return run_window();
    }
    match Command::parse(&arguments)? {
        Command::Help => {
            print_usage();
            Ok(())
        }
        Command::Install(options) => {
            let installed_at = match options.installed_at {
                Some(seconds) => seconds,
                None => marker::now_seconds()?,
            };
            let message = install(
                &options.target_dir,
                &options.executable,
                &options.channel,
                &options.installer_kind,
                installed_at,
            )?;
            println!("{message}");
            Ok(())
        }
    }
}

fn run_window() -> anyhow::Result<()> {
    let window = AppWindow::new()?;
    window.set_title_text("Axolotl Launcher".into());
    window.set_status_text("Ready to install.".into());

    let window_handle = window.as_weak();
    window.on_install_clicked(move || {
        let Some(window) = window_handle.upgrade() else {
            return;
        };
        window.set_busy(true);
        match install_current_executable() {
            Ok(message) => window.set_status_text(message.into()),
            Err(error) => window.set_status_text(format!("Install failed: {error}").into()),
        }
        window.set_busy(false);
    });

    window.run()?;
    Ok(())
}

fn install_current_executable() -> anyhow::Result<String> {
    let (target_dir, executable) = window_paths()?;
    install(
        &target_dir,
        &executable,
        "stable",
        "axl2-installer",
        marker::now_seconds()?,
    )
}

fn window_paths() -> anyhow::Result<(PathBuf, PathBuf)> {
    let executable = match std::env::var_os(INSTALL_EXECUTABLE_ENV) {
        Some(path) => PathBuf::from(path),
        None => std::env::current_exe()?,
    };
    let target_dir = match std::env::var_os(INSTALL_TARGET_ENV) {
        Some(path) => PathBuf::from(path),
        None => InstallMarker::install_dir_for_executable(&executable)?,
    };
    Ok((target_dir, executable))
}

fn install(
    target_dir: &Path,
    executable: &Path,
    channel: &str,
    installer_kind: &str,
    installed_at: u64,
) -> anyhow::Result<String> {
    let request = InstallRequest {
        target_dir: target_dir.to_path_buf(),
        executable: executable.to_path_buf(),
        channel: channel.to_owned(),
        installer_kind: installer_kind.to_owned(),
    };
    let plan = plan::plan(&request, installed_at)?;
    let marker = plan.publish()?;
    Ok(format!("Installed. Wrote {}.", marker.display()))
}

#[derive(Debug, PartialEq, Eq)]
enum Command {
    Help,
    Install(Options),
}

#[derive(Debug, PartialEq, Eq)]
struct Options {
    target_dir: PathBuf,
    executable: PathBuf,
    channel: String,
    installer_kind: String,
    installed_at: Option<u64>,
}

impl Command {
    fn parse(arguments: &[OsString]) -> anyhow::Result<Self> {
        let mut values = arguments.iter();
        let mut options = RawOptions::default();
        while let Some(argument) = values.next() {
            match argument.to_str() {
                Some("-h" | "--help") => return Ok(Self::Help),
                Some(flag) => options.apply(&mut values, flag)?,
                None => anyhow::bail!("Arguments must be valid Unicode."),
            }
        }
        Ok(Self::Install(Options {
            target_dir: options
                .target_dir
                .ok_or_else(|| anyhow::anyhow!("--install-target is required."))?,
            executable: options
                .executable
                .ok_or_else(|| anyhow::anyhow!("--executable is required."))?,
            channel: options.channel.unwrap_or_else(|| "stable".to_owned()),
            installer_kind: options
                .installer_kind
                .unwrap_or_else(|| "axl2-installer".to_owned()),
            installed_at: options.installed_at,
        }))
    }
}

#[derive(Debug, Default)]
struct RawOptions {
    target_dir: Option<PathBuf>,
    executable: Option<PathBuf>,
    channel: Option<String>,
    installer_kind: Option<String>,
    installed_at: Option<u64>,
}

impl RawOptions {
    fn apply(
        &mut self,
        values: &mut std::slice::Iter<'_, OsString>,
        flag: &str,
    ) -> anyhow::Result<()> {
        match flag {
            "--install-target" => self.target_dir = Some(PathBuf::from(next_value(values, flag)?)),
            "--executable" => self.executable = Some(PathBuf::from(next_value(values, flag)?)),
            "--channel" => self.channel = Some(text_value(next_value(values, flag)?, flag)?),
            "--installer-kind" => {
                self.installer_kind = Some(text_value(next_value(values, flag)?, flag)?);
            }
            "--installed-at" => {
                self.installed_at = Some(parse_seconds(next_value(values, flag)?, flag)?);
            }
            other => anyhow::bail!("Unknown argument {other}."),
        }
        Ok(())
    }
}

fn next_value<'a>(
    values: &mut std::slice::Iter<'a, OsString>,
    flag: &str,
) -> anyhow::Result<&'a OsString> {
    values
        .next()
        .ok_or_else(|| anyhow::anyhow!("{flag} needs a value."))
}

fn text_value(value: &OsString, flag: &str) -> anyhow::Result<String> {
    value
        .to_str()
        .map(str::to_owned)
        .ok_or_else(|| anyhow::anyhow!("{flag} must be valid UTF-8."))
}

fn parse_seconds(value: &OsString, flag: &str) -> anyhow::Result<u64> {
    let value = text_value(value, flag)?;
    value
        .parse::<u64>()
        .map_err(|_| anyhow::anyhow!("{flag} must be Unix seconds."))
}

fn print_usage() {
    println!(
        "Usage: axl2-installer --install-target <DIR> --executable <PATH> \
         [--channel <TOKEN>] [--installer-kind <TOKEN>] [--installed-at <SECONDS>]"
    );
    println!();
    println!("With no arguments, opens the installer window. With arguments, writes");
    println!("the install marker without a window.");
}
