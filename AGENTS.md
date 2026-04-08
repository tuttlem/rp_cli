# rp_cli Development Guidelines

Auto-generated from all feature plans. Last updated: 2026-04-09

## Active Technologies
- Rust 2024 workspace; `firmware` remains `no_std`, `cli` remains host-buildable Rust library + Existing `rp235x-hal`, `embedded-hal`, `panic-halt`, `rp-binary-info`; add `usb-device` and `usbd-serial` to `firmware` only; optional `heapless` for fixed-capacity line buffering if implementation needs a reusable line buffer type (002-usb-cdc-console)
- Static or stack-backed runtime state only; no persistent storage; fixed-size USB RX/TX and line buffers (002-usb-cdc-console)
- Rust 2024 workspace; `firmware` is `no_std`, `cli` is host-building Rust library + `rp235x-hal`, `embedded-hal`, `panic-halt`, `rp-binary-info`; no dependencies for `cli` initially (001-workspace-bring-up)
- Rust 2024 workspace; `cli` is a host-buildable std Rust library, `firmware` remains `no_std` + Existing workspace plus optional host-safe crates for deterministic parsing and fixed-capacity data structures in `cli`; `firmware` keeps `rp235x-hal`, `embedded-hal`, `panic-halt`, `rp-binary-info`, `usb-device`, and `usbd-serial` (003-cli-core)
- RAM-only runtime state; parser tokens, registry metadata, and command results remain in memory with no persistence (003-cli-core)

## Project Structure

```text
Cargo.toml
.cargo/config.toml
crates/
├── cli/
└── firmware/
specs/001-workspace-bring-up/
specs/002-usb-cdc-console/
specs/003-cli-core/
```

## Commands

- `cargo build -p cli`
- `cargo firmware-build`
- `cargo firmware-run`
- `cargo build -p firmware --target riscv32imac-unknown-none-elf`
- `cargo run -p firmware --target riscv32imac-unknown-none-elf`

## Code Style

Rust 2024 workspace; `firmware` is `no_std`, `cli` is host-building Rust library: Follow standard conventions

## Recent Changes
- 003-cli-core: Added Rust 2024 workspace; `cli` is a host-buildable std Rust library, `firmware` remains `no_std` + Existing workspace plus optional host-safe crates for deterministic parsing and fixed-capacity data structures in `cli`; `firmware` keeps `rp235x-hal`, `embedded-hal`, `panic-halt`, `rp-binary-info`, `usb-device`, and `usbd-serial`
- 002-usb-cdc-console: Added Rust 2024 workspace; `firmware` remains `no_std`, `cli` remains host-buildable Rust library + Existing `rp235x-hal`, `embedded-hal`, `panic-halt`, `rp-binary-info`; add `usb-device` and `usbd-serial` to `firmware` only; optional `heapless` for fixed-capacity line buffering if implementation needs a reusable line buffer type
- 001-workspace-bring-up: Added Rust 2024 workspace; `firmware` is `no_std`, `cli` is host-building Rust library + `rp235x-hal`, `embedded-hal`, `panic-halt`, `rp-binary-info`; no dependencies for `cli` initially

<!-- MANUAL ADDITIONS START -->
<!-- MANUAL ADDITIONS END -->
