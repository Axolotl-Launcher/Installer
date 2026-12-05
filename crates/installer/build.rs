// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

//! Compiles `src/ui/app.slint` into Rust at build time.

fn main() {
    slint_build::compile("src/ui/app.slint").expect("compile the installer UI");
}
