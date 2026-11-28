# Architectural Decisions

## ADR-001: Standalone Rust CLI for Design Tokens Pipeline
Status: accepted (2026-11-28)
Context: Profiling `node scripts/build_tokens.mjs --check` showed 155 ms total runtime, with 84% in Node.js startup/ESM loading and 16% in JS. Bridging `src/zen/tokens/` and `scripts/` individually over `napi-rs` made calls 1.6x–2.2x slower due to FFI crossing overhead.
Decision: Build a standalone pure Rust CLI (`rust/app`) covering `scripts/build_tokens.mjs`, `scripts/tokens_studio.mjs`, and `src/zen/tokens/tokens.mjs` (`--check`, `--from-studio [SOURCE]`, and default write mode), wiring `scripts-rs` (`end_state: scaffold`) and lifting to a pure binary with `app lift`. Remove the standalone `rust/tokens-rs` bridge crate so all token logic lives cleanly inside `scripts-rs` / `rust/app`.
Consequences: Zero N-API overhead at runtime; original `.mjs` files stay in place as reference until explicit cutover.

## ADR-002: Byte-for-Byte Output and UI/Extension Compatibility Boundary
Status: accepted (2026-11-28)
Context: The user requires zero UI appearance changes, zero behavioral differences in user interaction, and full extension/addon compatibility in Zen Browser.
Decision:
1. Generated outputs (`src/zen/common/styles/zen-tokens.css` and `src/zen/tokens/tokens-studio.json`), stdout/stderr messages, and exit codes must match `node scripts/build_tokens.mjs` byte-for-byte.
2. Browser chrome/UI modules under `src/zen/*` (running inside Firefox SpiderMonkey/XPCOM) remain untouched in JS/Gecko so UI rendering, user interactions, and Firefox add-ons/Zen Mods remain 100% compatible.
Consequences: `app record` / `app replay` verify exact byte-for-byte CLI parity including `--fresh` snapshots of `src/zen/tokens` and `src/zen/common/styles/zen-tokens.css`.

## ADR-003: Target Toolchain and Minimal Dependencies
Status: accepted (2026-11-28)
Context: Repository `rust-toolchain.toml` pins `rustc 1.95.0` on Linux x86_64.
Decision: Target `rust-version = "1.95"` across all Rust crates in `rust/` and restrict dependencies to minimal standard crates (`clap`, `serde_json`, `indexmap`).
Consequences: All `cargo fmt`, `cargo clippy -- -D warnings`, `cargo test`, and `rust-anything gate` checks run cleanly on the repo toolchain.
