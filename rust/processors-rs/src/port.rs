//! The Rust port of `tools/eslint-plugin-spidermonkey-js/lib/processors/`.

#![forbid(unsafe_code)]

use std::path::Path;

use serde_json::{Map, Value};

use crate::js;

const MACRO_KEYWORDS: [&str; 9] = [
    "ifdef", "if", "else", "elif", "endif", "include", "define", "undef", "error",
];

fn normalize_filename(filename: &Value) -> Result<String, String> {
    if filename.is_null() || js::is_undefined(filename) {
        return Err("TypeError: Cannot read properties of null (reading 'split')".to_string());
    }
    let s = if let Some(units) = js::string_units(filename) {
        String::from_utf16_lossy(&units)
    } else if let Some(s) = filename.as_str() {
        s.to_string()
    } else {
        return Err("TypeError: filename.split is not a function".to_string());
    };
    let sep = std::path::MAIN_SEPARATOR;
    if sep == '/' {
        Ok(s)
    } else {
        Ok(s.split(sep).collect::<Vec<_>>().join("/"))
    }
}

fn is_self_hosted_file(filename: &Value) -> Result<bool, String> {
    let normalized = normalize_filename(filename)?;
    let Some(idx) = normalized.find("js/src/builtin/") else {
        return Ok(false);
    };
    let Some(tail) = normalized[idx + "js/src/builtin/".len()..].strip_suffix(".js") else {
        return Ok(false);
    };
    Ok(!tail
        .chars()
        .any(|c| matches!(c, '\n' | '\r' | '\u{2028}' | '\u{2029}')))
}

fn contains_macro(line: &str) -> bool {
    let mut search = line;
    while let Some(pos) = search.find('#') {
        let after = &search[pos + 1..];
        if MACRO_KEYWORDS.iter().any(|kw| after.starts_with(kw)) {
            return true;
        }
        search = after;
    }
    false
}

fn try_read_file(file_path: &str) -> String {
    let path = Path::new(file_path);
    if !path.is_absolute() || !path.exists() {
        return String::new();
    }
    std::fs::read_to_string(path).unwrap_or_default()
}

fn as_num(v: &Value) -> Option<f64> {
    js::as_number(v)
}

fn create_fix(lines: &[&str], message: &Map<String, Value>) -> Result<Option<Value>, String> {
    let line = message.get("line").and_then(as_num).unwrap_or(f64::NAN);
    let column = message.get("column").and_then(as_num).unwrap_or(f64::NAN);
    let fix_val = message.get("fix");

    if line <= 0.0 || column <= 0.0 {
        return Ok(None);
    }
    if line > lines.len() as f64 {
        return Ok(None);
    }
    let Some(fix_obj) = fix_val.and_then(Value::as_object) else {
        return Err("TypeError: Cannot read properties of undefined (reading 'range')".to_string());
    };
    let Some(range) = fix_obj.get("range").and_then(Value::as_array) else {
        return Err("TypeError: Cannot read properties of undefined (reading '1')".to_string());
    };

    let line_idx = (line as usize).saturating_sub(1);
    let mut start_of_line: usize = 0;
    for l in lines.iter().take(line_idx) {
        start_of_line += l.encode_utf16().count() + 1;
    }
    let start = start_of_line as f64 + (column - 1.0);
    let r0 = range.first().and_then(as_num).unwrap_or(f64::NAN);
    let r1 = range.get(1).and_then(as_num).unwrap_or(f64::NAN);
    let end = start + (r1 - r0);

    let mut out = Map::new();
    out.insert(
        "text".to_string(),
        fix_obj.get("text").cloned().unwrap_or_else(js::undefined),
    );
    out.insert(
        "range".to_string(),
        Value::Array(vec![js::number(start), js::number(end)]),
    );
    Ok(Some(Value::Object(out)))
}

/// Port of `preprocess` (`tools/eslint-plugin-spidermonkey-js/lib/processors/self-hosted.js:67`).
pub fn preprocess(text: Value, filename: Value) -> Result<Value, String> {
    if !is_self_hosted_file(&filename)? {
        return Ok(Value::Array(vec![text]));
    }
    let text_str = if let Some(units) = js::string_units(&text) {
        String::from_utf16_lossy(&units)
    } else if let Some(s) = text.as_str() {
        s.to_string()
    } else {
        return Err("TypeError: text.split is not a function".to_string());
    };

    let mut lines: Vec<String> = text_str.split('\n').map(str::to_string).collect();
    let mut i = 0;
    while i < lines.len() {
        if !contains_macro(&lines[i]) {
            i += 1;
            continue;
        }
        while i < lines.len() {
            lines[i] = format!("// prettier-ignore -- {}", lines[i]);
            if !lines[i].ends_with('\\') {
                break;
            }
            i += 1;
        }
        i += 1;
    }

    Ok(Value::Array(vec![Value::String(lines.join("\n"))]))
}

/// Port of `postprocess` (`tools/eslint-plugin-spidermonkey-js/lib/processors/self-hosted.js:95`).
pub fn postprocess(messages: Value, filename: Value) -> Result<Value, String> {
    if !is_self_hosted_file(&filename)? {
        if let Some(arr) = messages.as_array() {
            let mut out = Vec::new();
            for item in arr {
                if let Some(sub) = item.as_array() {
                    out.extend(sub.iter().cloned());
                } else {
                    out.push(item.clone());
                }
            }
            return Ok(Value::Array(out));
        }
        if let Some(units) = js::string_units(&messages) {
            return Ok(Value::Array(
                units.into_iter().map(|u| js::utf16_string(&[u])).collect(),
            ));
        }
        return Err("TypeError: messages is not iterable".to_string());
    }

    let Some(arr) = messages.as_array() else {
        return Err("TypeError: messages.flat is not a function".to_string());
    };
    let mut flat = Vec::new();
    for item in arr {
        if let Some(sub) = item.as_array() {
            flat.extend(sub.iter().cloned());
        } else {
            flat.push(item.clone());
        }
    }

    let filename_str = normalize_filename(&filename)?;
    let mut cached_text: Option<String> = None;
    let mut result = Vec::with_capacity(flat.len());

    for mut message in flat {
        let has_truthy_fix = message
            .as_object()
            .and_then(|o| o.get("fix"))
            .is_some_and(|v| !v.is_null() && !js::is_undefined(v) && v != &Value::Bool(false));
        if has_truthy_fix {
            let text = cached_text.get_or_insert_with(|| try_read_file(&filename_str));
            let lines: Vec<&str> = text.split('\n').collect();
            let Some(msg_obj) = message.as_object_mut() else {
                continue;
            };
            match create_fix(&lines, msg_obj)? {
                Some(fix) => {
                    msg_obj.insert("fix".to_string(), fix);
                }
                None => {
                    msg_obj.shift_remove("fix");
                }
            }
        }
        result.push(message);
    }

    Ok(Value::Array(result))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preprocess_strips_macros_only_for_self_hosted() {
        let out = preprocess(
            Value::String("#define FOO(a) \\\n  (a + 1)\n#endif".to_string()),
            Value::String("js/src/builtin/Array.js".to_string()),
        )
        .unwrap();
        assert_eq!(
            out,
            serde_json::json!([
                "// prettier-ignore -- #define FOO(a) \\\n// prettier-ignore --   (a + 1)\n// prettier-ignore -- #endif"
            ])
        );

        let passthrough = preprocess(
            Value::String("#if 1".to_string()),
            Value::String("src/other.js".to_string()),
        )
        .unwrap();
        assert_eq!(passthrough, serde_json::json!(["#if 1"]));
    }

    #[test]
    fn postprocess_adjusts_and_drops_fixes() {
        let msgs = serde_json::json!([[
            {"line": 1, "column": 3, "fix": {"range": [10, 14], "text": "x"}},
            {"line": 0, "column": 1, "fix": {"range": [0, 1], "text": "y"}}
        ]]);
        let out = postprocess(msgs, Value::String("js/src/builtin/Array.js".to_string())).unwrap();
        assert_eq!(
            out,
            serde_json::json!([
                {"line": 1, "column": 3, "fix": {"text": "x", "range": [2, 6]}},
                {"line": 0, "column": 1}
            ])
        );
    }
}
