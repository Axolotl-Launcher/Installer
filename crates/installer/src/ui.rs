// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

//! Slint's generated module.
//!
//! The macros emit code we do not own, including `unwrap` in generated
//! accessors, so the workspace lint policy is relaxed for this module only.

#[allow(clippy::todo, clippy::unwrap_used)]
mod generated {
    slint::include_modules!();
}

pub use generated::AppWindow;
