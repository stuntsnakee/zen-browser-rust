# Glossary

| Original Term (JS) | Meaning | Rust Name |
| --- | --- | --- |
| `TOKENS_DIR` | Directory containing `*.tokens.json` and `tokens-studio.json` | `tokens_dir()` (`src/zen/tokens`) |
| `PULL_DIR` | Default Tokens Studio pull directory (`.tokens-studio`) | `pull_dir()` |
| `STUDIO_FILE` | Path to `src/zen/tokens/tokens-studio.json` | `studio_file()` |
| `OUTPUT` | Path to generated `src/zen/common/styles/zen-tokens.css` | `output_css_path()` |
| `ZenToken` | Parsed token entry (`name`, `file`, `group`, `categories`, `value`, `external`) | `ZenToken` |
| `loadZenTokens()` | Recursively loads and validates `*.tokens.json` | `load_zen_tokens_typed()` |
| `cssValue(token)` | Formats scalar or `light-dark(...)` CSS value | `css_value_string()` |
| `build()` | Builds `zen-tokens.css` content | `build_tokens_css()` |
| `buildStudioFile()` | Builds `tokens-studio.json` content | `build_studio_file()` |
| `importStudioTokens(source)` | Syncs Tokens Studio JSON back into `*.tokens.json` | `import_studio_tokens()` |
| `formatTokensFile(groups)` | Formats `*.tokens.json` with 80-col inline wrapping | `format_tokens_file()` |
| `preferFirefoxColor(text)` | Maps RGBA/hex literals to `--color-{white,black}-alpha-*` vars | `prefer_firefox_color()` |
