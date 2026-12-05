<!-- SPDX-FileCopyrightText: 2026 Axolotl Team -->
<!-- SPDX-License-Identifier: GPL-3.0-only -->

# Axolotl Installer

Installer for Axolotl Launcher, written in Rust with [Slint](https://slint.dev).

The installer's first job is the one the launcher depends on: after copying the
executable into place it writes `.axolotl-install.json` next to it. The launcher
reads that marker during its startup cascade to tell an installed launch apart
from a portable one, so the schema here must stay compatible with
`Project-Sundial`'s `backend/owners/storage/src/install_marker.rs`.

## Layout

```
crates/installer/
  build.rs           # compiles src/ui/app.slint
  src/ui/app.slint   # declarative UI
  src/lib.rs         # install logic the UI drives
  src/marker.rs      # the .axolotl-install.json contract
  src/plan.rs        # target validation before anything is written
  src/main.rs        # UI wiring
  src/ui.rs          # generated Slint module, lint-relaxed
  tests/             # black-box tests of the library
```

UI owns presentation only; every decision lives in the library so it is
testable without a window.

## Build and test

```sh
cargo run -p axl2_installer
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all --check
```

## Licensing

GPL-3.0-only. See `LICENSES/GPL-3.0-only.txt`.
