<!-- SPDX-FileCopyrightText: 2026 Axolotl Team -->
<!-- SPDX-License-Identifier: GPL-3.0-only -->

# Axolotl Installer

Installer for Axolotl Launcher, written in Rust with [Slint](https://slint.dev).

The installer's first job is the one the launcher depends on: after copying the
executable into place it writes `.axolotl-install.json` next to it. The launcher
reads that marker during its startup cascade to tell an installed launch apart
from a portable one, so the schema here must stay compatible with
`Project-Sundial`'s
`backend/contracts/install_marker/src/install_marker.rs`.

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

## Install decision

The marker is the installer's half of the launcher's startup cascade. A valid
`.axolotl-install.json` is P1 evidence, so a launcher started from the
installation directory uses the platform installed roots instead of treating
that directory as a portable archive.

- Windows and Linux: the marker is written beside the installed launcher
  executable.
- macOS: the executable must be `Contents/MacOS/<name>` inside a `.app`
  bundle. The marker is written to `<bundle>/Contents/Resources`, the same
  place the launcher looks.
- The schema, token rules, positive timestamp and 4096-byte read cap match
  `backend/contracts/install_marker/src/install_marker.rs` in Project-Sundial.

The installer refuses a target that already has any `.axolotl` entry, because
that directory belongs to the launcher's portable archive. It writes only the
marker and the marker's parent directory; it does not create the installed L0
root under the platform user data directory, the L1 device-user directory or
the L2 archive. Those absolute roots are resolved and created by the launcher,
and path construction for them lives in that repository.

## Headless install

Passing arguments writes the marker without a window. Both the install target
and the launcher executable are injected, so a test never touches the
developer's real installation:

```sh
cargo run -p axl2_installer -- \
  --install-target <DIR> \
  --executable <PATH> \
  --installed-at 1800000000
```

`--channel` and `--installer-kind` default to `stable` and `axl2-installer`.
Both paths must be absolute and the executable must already exist.

With no arguments the Slint window opens and installs the launcher at
`current_exe`. `AXL2_INSTALL_TARGET` and `AXL2_INSTALL_EXECUTABLE` point the
window at an installed launcher instead. On macOS that executable must be
inside a `.app` bundle; the packaged installer satisfies this, while a bare
`cargo run` does not. For a macOS development run, provide the bundle and its
launcher executable:

```sh
AXL2_INSTALL_TARGET=/Applications/AXLauncher.app \
AXL2_INSTALL_EXECUTABLE=/Applications/AXLauncher.app/Contents/MacOS/axlauncher \
  cargo run -p axl2_installer
```

## Launcher contract

The launcher lives in a separate repository, so the contract check compiles
its real `install_marker.rs` from a checkout instead of copying the parser
here. The `xtask` installs a marker into a scratch directory, then asks the
launcher's own `read_for_exe` to accept it:

```sh
AXL_LAUNCHER_SRC=/path/to/Project-Sundial \
  cargo run -p axl2_xtask -- launcher-contract
```

CI checks Project-Sundial out at the pinned commit recorded in
`.github/workflows/ci.yml` and runs the same command. Move the pin together
with that repository and the contract check must pass before the pin changes.

## Build and test

```sh
cargo run -p axl2_installer
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all --check
```

## Licensing

GPL-3.0-only. See `LICENSES/GPL-3.0-only.txt`.
