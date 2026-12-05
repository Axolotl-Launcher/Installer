// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

//! Installer logic that the Slint window drives.
//!
//! The UI owns presentation only; every decision lives here so it can be tested
//! without a window.

pub mod marker;
pub mod plan;
