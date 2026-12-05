<!-- SPDX-FileCopyrightText: 2026 Axolotl Team -->
<!-- SPDX-License-Identifier: GPL-3.0-only -->

# Working in the Axolotl Installer

Rust + Slint. The workspace is small on purpose: one crate, `axl2_installer`,
holding both install logic and the window that drives it.

## Start here

1. Run `git status --short --branch` and preserve existing work.
2. Read the target module before editing; `src/marker.rs` is a wire contract
   with Project-Sundial, not just an internal detail.
3. Keep presentation in `src/ui/app.slint` and decisions in `src/lib.rs`,
   `src/marker.rs` and `src/plan.rs`.

## Rules

- `src/marker.rs` must stay byte-compatible with the launcher's
  `install_marker.rs`: same file name, schema version and token rules.
- The installer must not write into an existing portable archive
  (`<target>/.axolotl`); refuse it instead.
- No `unsafe` code. Slint's generated module is the only exception and it
  carries its own `allow`.
- Write original code; follow the module's existing style.

## Verify

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo test --workspace --locked
```
