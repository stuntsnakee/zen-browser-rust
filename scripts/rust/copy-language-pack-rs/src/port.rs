//! The Rust port of `copy_language_pack.py`.

#![forbid(unsafe_code)]

use std::path::{Path, PathBuf};

use serde_json::Value;

/// Port of `get_language_code` (`copy_language_pack.py:13`).
pub fn get_language_code(lang_id: String) -> Result<String, String> {
    let language_maps_path = Path::new("locales").join("language-maps");
    if !language_maps_path.exists() {
        return Ok(lang_id);
    }
    let content =
        std::fs::read_to_string(&language_maps_path).map_err(|e| format!("OSError: {e}"))?;
    let prefix = format!("{lang_id}:");
    for line in content.lines() {
        if line.starts_with(&prefix)
            && let Some((_, mapped)) = line.split_once(':')
        {
            return Ok(mapped.trim().to_string());
        }
    }
    Ok(lang_id)
}

fn walk_and_copy(src_base: &Path, root: &Path, dst_base: &Path) -> Result<(), String> {
    let entries = std::fs::read_dir(root).map_err(|e| format!("OSError: {e}"))?;
    let mut subdirs: Vec<PathBuf> = Vec::new();
    let mut files: Vec<(String, PathBuf)> = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|e| format!("OSError: {e}"))?;
        let path = entry.path();
        let ft = entry.file_type().map_err(|e| format!("OSError: {e}"))?;
        if ft.is_dir() {
            subdirs.push(path);
        } else {
            files.push((entry.file_name().to_string_lossy().into_owned(), path));
        }
    }

    let rel = root
        .strip_prefix(src_base)
        .map_err(|e| format!("OSError: {e}"))?;
    let (mkdir_root, dest_root) = if rel.as_os_str().is_empty() {
        (dst_base.to_path_buf(), dst_base.join("."))
    } else {
        let p = dst_base.join(rel);
        (p.clone(), p)
    };
    std::fs::create_dir_all(&mkdir_root).map_err(|e| format!("OSError: {e}"))?;

    for (name, src_file) in files {
        let dest_file = dest_root.join(name);
        println!(
            "\tCopying {} to {}",
            src_file.display(),
            dest_file.display()
        );
        std::fs::copy(&src_file, &dest_file).map_err(|e| format!("OSError: {e}"))?;
    }

    for dir in subdirs {
        walk_and_copy(src_base, &dir, dst_base)?;
    }
    Ok(())
}

/// Port of `copy_files` (`copy_language_pack.py:65`).
pub fn copy_files(source: String, destination: String) -> Result<Value, String> {
    let src_path = Path::new(&source);
    if !src_path.exists() {
        return Err(format!(
            "FileNotFoundError: Source path '{source}' does not exist."
        ));
    }
    if src_path.is_dir() {
        walk_and_copy(src_path, src_path, Path::new(&destination))?;
    }
    Ok(Value::Null)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn get_language_code_returns_original_when_map_missing() {
        assert_eq!(get_language_code("tr".to_string()).unwrap(), "tr");
    }

    #[test]
    fn copy_files_errors_on_missing_and_copies_tree() {
        let err = copy_files(
            "/nonexistent_zen_lang_src".to_string(),
            "/tmp/x".to_string(),
        )
        .unwrap_err();
        assert!(err.starts_with("FileNotFoundError:"));

        let base = std::env::temp_dir().join("zen_copy_lang_test");
        let _ = std::fs::remove_dir_all(&base);
        let src = base.join("src");
        let dst = base.join("dst");
        std::fs::create_dir_all(src.join("sub")).unwrap();
        std::fs::write(src.join("a.txt"), b"hi").unwrap();
        std::fs::write(src.join("sub/b.txt"), b"ok").unwrap();

        copy_files(
            src.to_string_lossy().into_owned(),
            dst.to_string_lossy().into_owned(),
        )
        .unwrap();
        assert_eq!(std::fs::read(dst.join("a.txt")).unwrap(), b"hi");
        assert_eq!(std::fs::read(dst.join("sub/b.txt")).unwrap(), b"ok");
        let _ = std::fs::remove_dir_all(&base);
    }
}
