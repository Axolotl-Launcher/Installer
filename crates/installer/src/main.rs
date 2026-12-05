// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

//! Entry point for the Axolotl Launcher installer.

use axl2_installer::marker::now_seconds;
use axl2_installer::plan::{self, InstallRequest};

mod ui;

use slint::ComponentHandle as _;
use ui::AppWindow;

fn main() -> anyhow::Result<()> {
    let window = AppWindow::new()?;
    window.set_title_text("Axolotl Launcher".into());
    window.set_status_text("Ready to install.".into());

    let window_handle = window.as_weak();
    window.on_install_clicked(move || {
        let Some(window) = window_handle.upgrade() else {
            return;
        };
        window.set_busy(true);
        match install() {
            Ok(message) => window.set_status_text(message.into()),
            Err(error) => window.set_status_text(format!("Install failed: {error}").into()),
        }
        window.set_busy(false);
    });

    window.run()?;
    Ok(())
}

fn install() -> anyhow::Result<String> {
    let executable = std::env::current_exe()?;
    let target_dir = plan::current_install_dir(&executable)?;
    let request = InstallRequest {
        target_dir,
        channel: "stable".to_owned(),
        installer_kind: "axl2-installer".to_owned(),
    };
    let plan = plan::plan(&request, now_seconds()?)?;
    let marker = plan.publish()?;
    Ok(format!("Installed. Wrote {}.", marker.display()))
}
