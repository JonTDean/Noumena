//! Packs an external mod package directory into a hash-verified [`ModBundle`] for transfer.

use crate::handshake::ModBundle;
use std::{fs, path::Path};

const MAX_BUNDLE_BYTES: usize = 3 << 20;

/// Recursively collects regular files inside `dir` into a transferable [`ModBundle`].
pub fn pack_mod_dir(package_id: String, dir: &Path) -> Result<ModBundle, String> {
    let mut files = Vec::new();
    let mut total = 0usize;
    collect_dir(dir, dir, &mut files, &mut total)?;
    Ok(ModBundle::from_files(package_id, files))
}

fn collect_dir(
    root: &Path,
    cur: &Path,
    out: &mut Vec<(String, Vec<u8>)>,
    total: &mut usize,
) -> Result<(), String> {
    let mut entries: Vec<_> = fs::read_dir(cur)
        .map_err(|e| format!("read mod dir {}: {e}", cur.display()))?
        .collect::<Result<_, _>>()
        .map_err(|e| format!("dir entry {}: {e}", cur.display()))?;
    entries.sort_by_key(|e| e.file_name());
    for entry in entries {
        let path = entry.path();
        if path.is_dir() {
            collect_dir(root, &path, out, total)?;
        } else if path.is_file() {
            let rel = path
                .strip_prefix(root)
                .map_err(|e| e.to_string())?
                .to_string_lossy()
                .replace('\\', "/");
            let bytes = fs::read(&path).map_err(|e| format!("read {}: {e}", path.display()))?;
            *total = total.saturating_add(bytes.len());
            if *total > MAX_BUNDLE_BYTES {
                return Err(format!(
                    "mod bundle exceeds {MAX_BUNDLE_BYTES} byte transfer cap"
                ));
            }
            out.push((rel, bytes));
        }
    }
    Ok(())
}
