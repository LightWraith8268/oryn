//! The half that touches the filesystem: read a tree, execute a plan.

use crate::content::{is_text, rewrite, Rules};
use crate::plan::{norm, RebrandPlan};
use std::io;
use std::path::{Path, PathBuf};

const SKIP_DIRS: [&str; 5] = [".git", "target", "node_modules", "dist", ".jj"];

/// Read every file under `root` as `(repo-relative path, bytes)`.
pub fn read_tree(root: &Path) -> io::Result<Vec<(PathBuf, Vec<u8>)>> {
    let mut out = Vec::new();
    walk(root, root, &mut out)?;
    out.sort_by(|a, b| a.0.cmp(&b.0));
    Ok(out)
}

fn walk(root: &Path, dir: &Path, out: &mut Vec<(PathBuf, Vec<u8>)>) -> io::Result<()> {
    for entry in std::fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();

        if entry.file_type()?.is_dir() {
            if SKIP_DIRS.contains(&name.as_str()) {
                continue;
            }
            walk(root, &path, out)?;
        } else {
            let rel = path.strip_prefix(root).unwrap_or(&path).to_path_buf();
            out.push((PathBuf::from(norm(&rel)), std::fs::read(&path)?));
        }
    }
    Ok(())
}

/// Execute `plan` against the real tree at `root`.
///
/// Deletions first, then content edits, then renames deepest-first so that
/// parent directories empty cleanly and can be removed.
pub fn apply_plan(root: &Path, plan: &RebrandPlan, rules: &Rules) -> io::Result<()> {
    for rel in &plan.deletions {
        let abs = root.join(rel);
        if abs.exists() {
            std::fs::remove_file(&abs)?;
        }
    }

    for rel in &plan.edits {
        let abs = root.join(rel);
        let bytes = std::fs::read(&abs)?;
        if !is_text(&bytes) {
            continue;
        }
        let text = String::from_utf8_lossy(&bytes).to_string();
        std::fs::write(&abs, rewrite(&text, rules))?;
    }

    let mut renames = plan.renames.clone();
    renames.sort_by_key(|(from, _)| std::cmp::Reverse(from.components().count()));
    for (from, to) in &renames {
        let src = root.join(from);
        let dst = root.join(to);
        if !src.exists() {
            continue;
        }
        if let Some(parent) = dst.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::rename(&src, &dst)?;
    }

    prune_empty_dirs(root, root)?;
    Ok(())
}

/// Returns `true` when `dir` itself was removed, and `false` otherwise, so a
/// caller can tell whether it still has a surviving child.
fn prune_empty_dirs(root: &Path, dir: &Path) -> io::Result<bool> {
    let name = dir
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default();
    if dir != root && SKIP_DIRS.contains(&name.as_str()) {
        return Ok(false);
    }

    // Collect before mutating: deleting a child while a `read_dir` iterator is
    // still open over the parent fails on Windows with DirectoryNotEmpty.
    let children: Vec<(PathBuf, bool)> = std::fs::read_dir(dir)?
        .filter_map(|e| e.ok())
        .map(|e| {
            let is_dir = e.file_type().map(|t| t.is_dir()).unwrap_or(false);
            (e.path(), is_dir)
        })
        .collect();

    let mut empty = true;
    for (path, is_dir) in children {
        if is_dir {
            if !prune_empty_dirs(root, &path)? {
                empty = false;
            }
        } else {
            empty = false;
        }
    }

    if empty && dir != root {
        std::fs::remove_dir(dir)?;
        return Ok(true);
    }
    Ok(false)
}
