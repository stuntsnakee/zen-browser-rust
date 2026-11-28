# Architectural Decisions (scripts/update_service_dumps)

## ADR-001: Pure Rust CLI for `update_service_dumps.py`
Status: accepted (2026-11-28)
Context: `merge_dumps` over PyO3 added FFI conversion overhead (`1.7x slower`).
Decision: Wire `update-service-dumps-rs` (`end_state: scaffold`) into `scripts/rust/app` (`update_service_dumps`) and lift to a standalone pure Rust binary with `app lift`.
Consequences: Zero Python startup or PyO3 crossing overhead; `scripts/update_service_dumps.py` stays untouched as reference.
