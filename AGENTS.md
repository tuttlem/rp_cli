# rp_cli Development Guidelines

Auto-generated from all feature plans. Last updated: 2026-04-08

## Active Technologies

- Rust 2024 workspace; `firmware` is `no_std`, `cli` is host-building Rust library + `rp235x-hal`, `embedded-hal`, `panic-halt`, `rp-binary-info`; no dependencies for `cli` initially (001-workspace-bring-up)

## Project Structure

```text
Cargo.toml
.cargo/config.toml
crates/
├── cli/
└── firmware/
specs/001-workspace-bring-up/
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

- 001-workspace-bring-up: Added Rust 2024 workspace; `firmware` is `no_std`, `cli` is host-building Rust library + `rp235x-hal`, `embedded-hal`, `panic-halt`, `rp-binary-info`; no dependencies for `cli` initially

<!-- MANUAL ADDITIONS START -->
<!-- MANUAL ADDITIONS END -->
