<!-- SPDX-FileCopyrightText: 2026 Axolotl Team -->
<!-- SPDX-License-Identifier: GPL-3.0-only -->

# Contributing

## Requirements

- Rust: the pin in `rust-toolchain.toml` (1.100.0). `rustup` installs it on
  first build.
- Linux only: `libfontconfig1-dev`. Slint shapes text through fontique, which
  links fontconfig. `sudo apt-get install -y libfontconfig1-dev`.
- A desktop session: Slint needs a windowing backend only for `cargo run`.
  Builds and tests do not open a window.

## Before opening a pull request

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo test --workspace --locked
cargo deny check
typos
reuse lint
```

The launcher contract check needs an Axolotl Launcher checkout. It compiles
that repository's real marker reader, so run it after changing anything in
`src/marker.rs`, `src/plan.rs` or the headless install path:

```sh
AXL_LAUNCHER_SRC=/path/to/Project-Sundial \
  cargo run -p axl2_xtask -- launcher-contract
```

CI runs the build and test matrix on Ubuntu, Windows and macOS, and the
launcher contract check on Ubuntu.

## Commits

Conventional Commits (`feat:`, `fix:`, `docs:`, ...). Every commit needs a DCO
`Signed-off-by` trailer. When an agent wrote part of the change, add
`Assisted-by: <tool>` and never list the tool as `Co-authored-by`. Merge
commits whose tree a fresh automatic merge of their two parents reproduces are
exempt, because they have no single author to certify; a merge that resolved a
conflict, kept one side of it, added content of its own, or combined more than
two parents still needs the trailer.
