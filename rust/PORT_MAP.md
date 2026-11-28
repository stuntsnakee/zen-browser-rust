# Port map: zen-browser-rust

2 of 44 units have a Rust port; no original changed since it was recorded.

## Ports

| Unit | Crate | In Rust | Kept in the original | Cases | Last diff | Original |
| --- | --- | --- | --- | ---: | ---: | --- |
| `scripts/` | `rust/scripts-rs` | `preferFirefoxColor`, `buildStudioFile`, `formatTokensFile`, `importStudioTokens` | - | 263 | 263/263 | unchanged |
| `tools/eslint-plugin-spidermonkey-js/lib/processors/` | `rust/processors-rs` | `preprocess`, `postprocess` | - | 183 | 183/183 | unchanged |

## Whole app

| Glue | Runs |
| --- | --- |
| `rust/app/src/units/scripts.rs` | Rust only |

## Not ported yet

In the order `analyze` suggests.

| Unit | Status | Lines | Exports | Readiness |
| --- | --- | ---: | ---: | ---: |
| `src/zen/tokens/` | ready | 94 | 3 | 88 |
| `src/zen/tabs/` | ready | 1243 | 1 | 53 |
| `tools/eslint-plugin-spidermonkey-js/lib/environments/` | blocked | 123 | 0 | 87 |
| `src/zen/` | ready | 290 | 0 | 97 |
| `src/zen/common/` | ready | 391 | 0 | 89 |
| `src/zen/settings/` | ready | 426 | 0 | 76 |
| `src/zen/window-drag/actors/` | caution | 286 | 2 | 88 |
| `src/zen/common/sys/ui/` | caution | 169 | 2 | 89 |
| `src/zen/common/actors/` | caution | 212 | 2 | 89 |
| `src/zen/mods/actors/` | caution | 173 | 2 | 87 |
| `src/zen/about/` | ready | 349 | 0 | 82 |
| `src/zen/kbs/` | ready | 483 | 0 | 73 |
| `src/zen/downloads/` | ready | 451 | 0 | 77 |
| `src/zen/boosts/actors/` | caution | 486 | 2 | 71 |
| `src/browser/components/preferences/` | ready | 580 | 0 | 70 |
| `src/zen/media/` | caution | 665 | 1 | 69 |
| `src/zen/mods/` | ready | 553 | 0 | 59 |
| `src/zen/vendor/` | caution | 1 | 0 | 37 |
| `tools/eslint-plugin-spidermonkey-js/lib/` | ready | 10 | 0 | 100 |
| `src/zen/compact-mode/` | ready | 925 | 0 | 73 |
| `src/zen/welcome/` | ready | 952 | 0 | 62 |
| `src/zen/space-routing/` | caution | 628 | 1 | 61 |
| `src/zen/common/sys/` | ready | 1062 | 0 | 54 |
| `src/zen/migration/` | caution | 733 | 2 | 48 |
| `src/zen/little-window/` | ready | 926 | 0 | 52 |
| `src/zen/glance/` | caution | 1389 | 0 | 49 |
| `src/zen/live-folders/providers/` | caution | 625 | 2 | 45 |
| `src/zen/drag-and-drop/` | caution | 1771 | 0 | 36 |
| `src/zen/live-folders/` | caution | 1050 | 2 | 33 |
| `src/zen/settings/sections/` | caution | 1715 | 9 | 27 |
| `src/zen/common/modules/` | caution | 2218 | 7 | 26 |
| `src/zen/sync/` | caution | 1654 | 6 | 14 |
| `src/zen/split-view/` | caution | 2147 | 0 | 19 |
| `src/zen/share/` | caution | 1077 | 1 | 17 |
| `src/zen/folders/` | caution | 2290 | 1 | 9 |
| `src/zen/sessionstore/` | caution | 2054 | 1 | 13 |
| `src/zen/urlbar/` | caution | 2286 | 7 | 11 |
| `src/zen/spaces/` | caution | 7385 | 4 | 0 |
| `src/zen/library/` | caution | 2590 | 17 | 0 |
| `src/zen/library/sections/` | caution | 3714 | 8 | 0 |
| `src/zen/boosts/` | caution | 3844 | 6 | 0 |
| `src/zen/common/emojis/` | caution | 11498 | 0 | 0 |

1 of these unit has no port on purpose (1 blocked, 0 kept in the original), so 41 units are left to port:

- `tools/eslint-plugin-spidermonkey-js/lib/environments/`: blocked, Uses dynamic code (eval, new Function or computed imports)

Regenerate with `rust-anything map --write`. Commit this file: when the original changes upstream, the next map marks every port whose recording it outdated.
