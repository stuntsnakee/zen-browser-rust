# Port map: scripts

2 of 12 units have a Rust port; no original changed since it was recorded.

## Ports

| Unit | Crate | In Rust | Kept in the original | Cases | Last diff | Original |
| --- | --- | --- | --- | ---: | ---: | --- |
| `copy_language_pack.py` | `rust/copy-language-pack-rs` | `get_language_code`, `copy_files` | `copy_browser_locales` | 447 | 447/447 | unchanged |
| `update_service_dumps.py` | `rust/update-service-dumps-rs` | `merge_dumps` | `main` | 92 | 92/92 | unchanged |

## Whole app

| Glue | Runs |
| --- | --- |
| `rust/app/src/units/update_service_dumps.rs` | Rust only |

## Not ported yet

In the order `analyze` suggests.

| Unit | Status | Lines | Exports | Readiness |
| --- | --- | ---: | ---: | ---: |
| `run_tests.py` | ready | 59 | 2 | 92 |
| `import_external_tests.py` | ready | 110 | 8 | 91 |
| `download_pgo_extended_corpus.py` | ready | 42 | 2 | 96 |
| `update_external_patches.py` | ready | 95 | 4 | 88 |
| `check_rc_response.py` | ready | 74 | 7 | 95 |
| `prepare-flatpak-release.py` | ready | 62 | 4 | 93 |
| `update_ff.py` | ready | 74 | 5 | 94 |
| `json_with_comments.py` | caution | 8 | 1 | 93 |
| `update_ts_types.py` | caution | 39 | 1 | 99 |
| `update_en_US_packs.py` | ready | 3 | 0 | 100 |

Regenerate with `rust-anything map --write`. Commit this file: when the original changes upstream, the next map marks every port whose recording it outdated.
