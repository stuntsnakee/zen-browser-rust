# Migration Map (scripts/)

| Unit | State | Crate / Binary | Notes |
| --- | --- | --- | --- |
| `update_service_dumps.py` | done (2026-11-28) | `scripts/rust/update-service-dumps-rs` + `scripts/rust/app` | Lifted to pure Rust binary (`target/release/update_service_dumps`); `app replay` 4/4 passed, `app drift` clean (**24.6x** faster) |
| `copy_language_pack.py` | done (2026-11-28) | `scripts/rust/copy-language-pack-rs` + `scripts/rust/copy-language-pack-cli` | `copy-language-pack-rs` gate passed (447/447) and enabled; standalone CLI (`target/release/copy_language_pack`) verified on real `locales/` (**21.3x** faster) |
| `import_external_tests.py` | done (2026-11-28) | `scripts/rust/import-external-tests-cli` | Pure Rust CLI (`target/release/import_external_tests`); `clippy`, `cargo test` (1/1) and E2E parity passed (**31.6x** faster) |
| `prepare-flatpak-release.py` | done (2026-11-28) | `scripts/rust/prepare-flatpak-release-cli` | Pure Rust CLI (`target/release/prepare_flatpak_release`); `clippy`, `cargo test` (1/1) and E2E parity passed (**1.3x** faster on 12 MB SHA-256) |
| `update_external_patches.py` | done (2026-11-28) | `scripts/rust/update-external-patches-cli` | Pure Rust CLI (`target/release/update_external_patches`) with parallel HTTP downloads; `clippy`, `cargo test` (1/1) and local HTTP E2E parity passed (**9.4x** faster) |
| `download_pgo_extended_corpus.py` | done (2026-11-28) | `scripts/rust/download-pgo-extended-corpus-cli` | Pure Rust CLI (`target/release/download_pgo_extended_corpus`); `clippy`, `cargo test` (1/1) and local HTTP+tar.gz E2E parity passed (**52.7x** faster) |
