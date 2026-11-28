# Rust migration plan: zen-browser-rust (TypeScript/JavaScript)

2 packages, 121 source files (62150 lines), 779 test files, 0 UI files, grouped into 44 units.

| Ready | Caution | Blocked | Keep in source language |
| ---: | ---: | ---: | ---: |
| 17 | 26 | 1 | 0 |

> 2 files had parse errors; their units are marked caution.

## Start here

Best first ports: safe to port (readiness) and worth porting (loops and string work, tests, size).

| # | Unit | Lines | Priority | Readiness | Tests | Bridge | Main risks |
| ---: | --- | ---: | ---: | ---: | ---: | --- | --- |
| 1 | `src/zen/tokens/` | 94 | 72 | 88 | 0 | napi-rs | Intl and locale-aware strings (1); Insertion-ordered maps and object keys (5); Exceptions (4) |
| 2 | `scripts/` | 553 | 57 | 65 | 0 | napi-rs | String offsets and slicing (4); Insertion-ordered maps and object keys (13); Dynamic typing (1) |
| 3 | `src/zen/tabs/` | 1243 | 41 | 53 | 0 | napi-rs | Async and promises (18); Class inheritance (3); Insertion-ordered maps and object keys (1) |

### `src/zen/tokens/`

94 lines in 1 file, wave 0, priority 72, readiness 88, bridge **napi-rs**.

- Leaf: imports no other unit.
- Intl and locale-aware strings x1: `src/zen/tokens/tokens.mjs:23`
- Insertion-ordered maps and object keys x5: `src/zen/tokens/tokens.mjs:36`, `src/zen/tokens/tokens.mjs:40`, `src/zen/tokens/tokens.mjs:44`
- Exceptions x4: `src/zen/tokens/tokens.mjs:46`, `src/zen/tokens/tokens.mjs:51`, `src/zen/tokens/tokens.mjs:58`
- JSON round-trips x1: `src/zen/tokens/tokens.mjs:39`

### `scripts/`

553 lines in 2 files, wave 1, priority 57, readiness 65, bridge **napi-rs**.

- Imports `src/zen/tokens/`: port it first, or port them together.
- String offsets and slicing x4: `scripts/build_tokens.mjs:60`, `scripts/tokens_studio.mjs:70`, `scripts/tokens_studio.mjs:101`
- Insertion-ordered maps and object keys x13: `scripts/build_tokens.mjs:30`, `scripts/tokens_studio.mjs:38`, `scripts/tokens_studio.mjs:39`
- Dynamic typing x1: `scripts/tokens_studio.mjs:55`
- JSON round-trips x12: `scripts/tokens_studio.mjs:215`, `scripts/tokens_studio.mjs:286`, `scripts/tokens_studio.mjs:291`
- Number semantics x6: `scripts/tokens_studio.mjs:70`, `scripts/tokens_studio.mjs:85`, `scripts/tokens_studio.mjs:101`
- Exceptions x2: `scripts/build_tokens.mjs:53`, `scripts/tokens_studio.mjs:360`

### `src/zen/tabs/`

1243 lines in 3 files, wave 0, priority 41, readiness 53, bridge **napi-rs**.

- 2 imports use aliases or virtual modules and were not followed.
- Leaf: imports no other unit.
- Async and promises x18: `src/zen/tabs/ZenPinnedTabManager.mjs:171`, `src/zen/tabs/ZenPinnedTabManager.mjs:174`, `src/zen/tabs/ZenPinnedTabManager.mjs:246`
- Class inheritance x3: `src/zen/tabs/ZenEssentialsPromo.mjs:13`, `src/zen/tabs/ZenPinnedTabManager.mjs:66`, `src/zen/tabs/ZenTabRenamer.mjs:10`
- Insertion-ordered maps and object keys x1: `src/zen/tabs/ZenPinnedTabManager.mjs:329`
- Exceptions x7: `src/zen/tabs/ZenPinnedTabManager.mjs:87`, `src/zen/tabs/ZenPinnedTabManager.mjs:273`, `src/zen/tabs/ZenPinnedTabManager.mjs:297`
- Number semantics x4: `src/zen/tabs/ZenPinnedTabManager.mjs:1147`, `src/zen/tabs/ZenPinnedTabManager.mjs:1149`, `src/zen/tabs/ZenPinnedTabManager.mjs:1171`
- JSON round-trips x1: `src/zen/tabs/ZenPinnedTabManager.mjs:168`

## Order by package

Packages come after the workspace packages they use. Inside a package, port by wave: a unit's imports are in earlier waves.

### 1. zen-desktop (`.`, node, 779 test files)

| Wave | Unit | Status | Lines | Readiness | Bridge | Main risks |
| ---: | --- | --- | ---: | ---: | --- | --- |
| 0 | `src/zen/` | ready | 290 | 97 | napi-rs | - |
| 0 | `src/zen/common/` | ready | 391 | 89 | napi-rs | Insertion-ordered maps and object keys (1); Async and promises (1) |
| 0 | `src/zen/common/actors/` | caution | 212 | 89 | napi-rs | Async and promises (2); Class inheritance (2) |
| 0 | `src/zen/common/sys/ui/` | caution | 169 | 89 | napi-rs | Async and promises (4); Insertion-ordered maps and object keys (1) |
| 0 | `src/zen/tokens/` | ready | 94 | 88 | napi-rs | Intl and locale-aware strings (1); Insertion-ordered maps and object keys (5) |
| 0 | `src/zen/window-drag/actors/` | caution | 286 | 88 | napi-rs | Insertion-ordered maps and object keys (2); Class inheritance (2) |
| 0 | `src/zen/mods/actors/` | caution | 173 | 87 | napi-rs | Async and promises (20); Class inheritance (2) |
| 0 | `src/zen/about/` | ready | 349 | 82 | napi-rs | String offsets and slicing (3); Async and promises (2) |
| 0 | `src/zen/downloads/` | ready | 451 | 77 | napi-rs | Async and promises (14); Class inheritance (2) |
| 0 | `src/zen/compact-mode/` | ready | 925 | 73 | napi-rs | Async and promises (5); Dynamic typing (1) |
| 0 | `src/zen/kbs/` | ready | 483 | 73 | napi-rs | Async and promises (18); Insertion-ordered maps and object keys (14) |
| 0 | `src/zen/boosts/actors/` | caution | 486 | 71 | napi-rs | Async and promises (15); Insertion-ordered maps and object keys (3) |
| 0 | `src/browser/components/preferences/` | ready | 580 | 70 | napi-rs | Intl and locale-aware strings (1); Async and promises (30) |
| 0 | `src/zen/media/` | caution | 665 | 69 | napi-rs | String offsets and slicing (3); Insertion-ordered maps and object keys (3) |
| 0 | `src/zen/welcome/` | ready | 952 | 62 | napi-rs | Async and promises (56); Insertion-ordered maps and object keys (3) |
| 0 | `src/zen/space-routing/` | caution | 628 | 61 | napi-rs | String offsets and slicing (1); Regex features the `regex` crate lacks (1) |
| 0 | `src/zen/mods/` | ready | 553 | 59 | napi-rs | Intl and locale-aware strings (1); Async and promises (77) |
| 0 | `src/zen/common/sys/` | ready | 1062 | 54 | napi-rs | String offsets and slicing (1); Async and promises (75) |
| 0 | `src/zen/tabs/` | ready | 1243 | 53 | napi-rs | Async and promises (18); Class inheritance (3) |
| 0 | `src/zen/little-window/` | ready | 926 | 52 | napi-rs | String offsets and slicing (2); Intl and locale-aware strings (1) |
| 0 | `src/zen/glance/` | caution | 1389 | 49 | napi-rs | Async and promises (24); Insertion-ordered maps and object keys (2) |
| 0 | `src/zen/migration/` | caution | 733 | 48 | napi-rs | Date parsing (2); Async and promises (37) |
| 0 | `src/zen/live-folders/providers/` | caution | 625 | 45 | napi-rs | String offsets and slicing (1); Intl and locale-aware strings (1) |
| 0 | `src/zen/vendor/` | caution | 1 | 37 | napi-rs | String offsets and slicing (21); Insertion-ordered maps and object keys (99) |
| 0 | `src/zen/drag-and-drop/` | caution | 1771 | 36 | napi-rs | String offsets and slicing (6); Insertion-ordered maps and object keys (2) |
| 0 | `src/zen/live-folders/` | caution | 1050 | 33 | napi-rs | Regex features the `regex` crate lacks (3); Intl and locale-aware strings (1) |
| 0 | `src/zen/settings/sections/` | caution | 1715 | 27 | napi-rs | String offsets and slicing (4); Async and promises (52) |
| 0 | `src/zen/common/modules/` | caution | 2218 | 26 | napi-rs | Async and promises (34); Insertion-ordered maps and object keys (6) |
| 0 | `src/zen/split-view/` | caution | 2147 | 19 | napi-rs | String offsets and slicing (13); Insertion-ordered maps and object keys (5) |
| 0 | `src/zen/share/` | caution | 1077 | 17 | napi-rs | String offsets and slicing (7); Date parsing (3) |
| 0 | `src/zen/sync/` | caution | 1654 | 14 | napi-rs | String offsets and slicing (2); Insertion-ordered maps and object keys (30) |
| 0 | `src/zen/sessionstore/` | caution | 2054 | 13 | napi-rs | String offsets and slicing (3); Async and promises (60) |
| 0 | `src/zen/urlbar/` | caution | 2286 | 11 | napi-rs | String offsets and slicing (3); Async and promises (15) |
| 0 | `src/zen/folders/` | caution | 2290 | 9 | napi-rs | String offsets and slicing (1); Async and promises (52) |
| 0 | `src/zen/boosts/` | caution | 3844 | 0 | napi-rs | String offsets and slicing (2); Regex features the `regex` crate lacks (1) |
| 0 | `src/zen/common/emojis/` | caution | 11498 | 0 | napi-rs | Async and promises (2); Class inheritance (1) |
| 0 | `src/zen/library/` | caution | 2590 | 0 | napi-rs | String offsets and slicing (6); Intl and locale-aware strings (1) |
| 0 | `src/zen/library/sections/` | caution | 3714 | 0 | napi-rs | Intl and locale-aware strings (7); String offsets and slicing (6) |
| 0 | `src/zen/spaces/` | caution | 7385 | 0 | napi-rs | String offsets and slicing (18); Intl and locale-aware strings (1) |
| 1 | `src/zen/settings/` | ready | 426 | 76 | napi-rs | String offsets and slicing (1); Insertion-ordered maps and object keys (7) |
| 1 | `scripts/` | ready | 553 | 65 | napi-rs | String offsets and slicing (4); Insertion-ordered maps and object keys (13) |

### 2. tools/eslint-plugin-spidermonkey-js (`tools/eslint-plugin-spidermonkey-js`, node, 0 test files)

| Wave | Unit | Status | Lines | Readiness | Bridge | Main risks |
| ---: | --- | --- | ---: | ---: | --- | --- |
| 0 | `tools/eslint-plugin-spidermonkey-js/lib/processors/` | ready | 79 | 97 | napi-rs | - |
| 0 | `tools/eslint-plugin-spidermonkey-js/lib/environments/` | blocked | 123 | 87 | napi-rs | String offsets and slicing (1); Dynamic code (eval, new Function, computed import) (1) |
| 1 | `tools/eslint-plugin-spidermonkey-js/lib/` | ready | 10 | 100 | napi-rs | - |

## npm dependencies

| Package | Units | Rust | Fit | Note |
| --- | ---: | --- | --- | --- |
| `devtools` | 1 | ? | unknown |  |

## Blocked

- `tools/eslint-plugin-spidermonkey-js/lib/environments/`: Uses dynamic code (eval, new Function or computed imports).

## Risk guide

- **String offsets and slicing** (High): Rust slices strings at UTF-8 byte offsets that fall on character boundaries. Convert offsets from the source's indexing units as needed and test with non-ASCII text.
- **Regex features the `regex` crate lacks** (High): Lookaround, backreferences and the `y` flag are not in the `regex` crate. Use `fancy-regex` for those patterns, or rewrite them, and test them on non-ASCII text: `\w`, `\b` and case-insensitive matching differ between engines even where a pattern compiles. JS `/i` without `u` never matches a non-ASCII letter to an ASCII one, Rust `(?i)` does (`ſ` matches `s`, the Kelvin sign `K` matches `k`): write `(?i-u)` or compare with `eq_ignore_ascii_case`.
- **Regexes built at runtime** (High): Patterns come from data or config in JS syntax. Rust regex syntax differs, so user-visible behavior can change. Pin it with tests on real patterns.
- **Dynamic code (eval, new Function, computed import)** (High): eval, new Function and computed imports have no Rust equivalent. Keep this part in JS or replace it with an explicit registry.
- **Dynamic typing** (Medium): Values whose shape is checked at runtime need an explicit Rust enum or `serde_json::Value`.
- **Insertion-ordered maps and object keys** (Medium): JS Map, Set and object keys keep insertion order. `HashMap` does not: use `indexmap` wherever order reaches output. With serde_json's `preserve_order`, `Map::remove` swaps the last key into the hole: use `shift_remove` for JS `delete`. Sort with `js::sort` when a comparator can return NaN: the order then depends on V8's algorithm.
- **Exceptions** (Low): Represent source exceptions with `Result`. Preserve the original exception type and message when errors cross the bridge.
- **Async and promises** (Medium): Promises become futures. Bridge with napi-rs `async fn` or `wasm-bindgen-futures`, or keep the async shell in JS and port the sync core.
- **Generators** (Medium): Lazy generators become iterators, or return a collected Vec across the bridge.
- **Class inheritance** (Medium): Class hierarchies become traits plus composition; `instanceof` checks become enums.
- **Reflection and prototypes** (Medium): Proxy, Reflect, Symbol and prototype tricks need a redesign, not a translation.
- **Number semantics** (Low): JS numbers are f64; bitwise ops truncate to i32; parseInt is lenient. Pick Rust integer types deliberately. Printing differs: `${n}` gives `1e+21`, `1e-7` and `0` for -0 where Rust's `{}` does not, so use `js::number_to_string`. `Math.round` rounds halves up (-2.5 gives -2), Rust's `round` away from zero: use `js::math_round`. `toFixed` rounds exact halves up ((2.5).toFixed(0) is "3"), Rust's `{:.0}` to even.
- **JSON round-trips** (Low): JSON.stringify key order and number formatting must match `serde_json` output if the result is user-visible.
- **Clock and random numbers** (Low): Results that depend on the time or on random numbers differ on every run, so a plain recording cannot pin them down. Record with `record --pin-clock` (TS/JS with the napi bridge, Python): `Date.now()`, `new Date()` and `Math.random` (`time.time`, `datetime.now` and `random`) then return fixed values during record, diff and gate, and the port reads the same ones from `src/port/pinned.rs` (`now_ms()`, `random()`, a documented mulberry32). Or pass the time and the seed in as parameters.
- **Intl and locale-aware strings** (High): `Intl.Segmenter`, `Intl.Collator`, `normalize` and the `toLocale*` methods run on the engine's ICU data. ICU4X (`icu_segmenter`, `icu_collator`, `icu_normalizer`) covers them, but engines still differ at the edges: V8 splits a katakana compound such as "ドラゴンクエスト" with its CJK dictionary where ICU4X keeps it whole. Record CJK, Thai and accented inputs, and list a difference you accept in `known-diffs.jsonl`.
- **Date parsing** (High): `Date.parse` and `new Date(string)` accept implementation-defined formats: V8 takes `Wed, 25 Nov 2026 10:00:00 GMT`, `May 1, 21` and `Wed Sep 1 2021 08:43:51 (Coordinated Universal Time)`, rolls `2026-02-30` over to 2 March, and reads a date-time without a zone in local time. No crate parses the same set. Port the formats the data really holds, and test them with a generator of date strings, not only the recorded cases: dates inside other encodings rarely come out of `record` or `fuzz`.
- **URL and encoding APIs** (Medium): `new URL` and `URLSearchParams` follow the WHATWG URL standard: the `url` crate does too (`host` with a default port dropped, IDNA to Punycode, `query_pairs` for `searchParams`). `atob` validates its input before decoding, `TextDecoder` replaces bad UTF-8 and drops a leading BOM, `btoa` takes Latin-1: port each exactly, and record malformed inputs.
