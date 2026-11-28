# Migration Map

Goal: Pure Rust CLI (`rust/app`) for the `build_tokens` design-tokens pipeline (`scripts/build_tokens.mjs` + `scripts/tokens_studio.mjs` + `src/zen/tokens/tokens.mjs`), plus any non-UI build/lint tooling that preserves 100% browser UI and extension compatibility.

## Decisions Index
- [ADR-001](DECISIONS.md#adr-001-standalone-rust-cli-for-design-tokens-pipeline)
- [ADR-002](DECISIONS.md#adr-002-byte-for-byte-output-and-uiextension-compatibility-boundary)
- [ADR-003](DECISIONS.md#adr-003-target-toolchain-and-minimal-dependencies)

## Units (Design Tokens CLI)

| Unit | State | Crate | Notes |
| --- | --- | --- | --- |
| `src/zen/tokens/` + `scripts/` | done (2026-11-28) | `rust/scripts-rs` + `rust/app` | Lifted to pure Rust binary (`rust/app/target/release/build_tokens`); `scripts-rs` gate passed (263/263), `app replay` 5/5 passed (0% fallback), `app drift` clean |

## Remaining Non-UI Candidates
- `tools/eslint-plugin-spidermonkey-js/lib/processors/` (ready, 79 lines) and `lib/` (ready, 10 lines)
- Python build/CI scripts under `scripts/*.py` (`run_tests.py`, `update_ff.py`, `update_service_dumps.py`, `import_external_tests.py`, etc.)

## Out of Scope (Preserving UI & Extension Compatibility)
- `src/zen/*` Firefox/Gecko chrome JS/MJS modules (`tabs`, `spaces`, `sessionstore`, `urlbar`, `mods`, `boosts`, etc.): run inside SpiderMonkey/XPCOM; kept in JS/Gecko per ADR-002.
- `tools/eslint-plugin-spidermonkey-js/lib/environments/`: blocked by dynamic code (`eval`).
