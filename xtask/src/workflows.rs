//! Every GitHub workflow that the packaging scripts read must exist.
//!
//! The import deleted upstream's workflows, because they called a shared actions repository that
//! carries no licence. It did not delete the packaging code that reads them. What is left is a
//! Python test suite that opens `.github/workflows/nightly.yml` on its first line of work and
//! dies on `FileNotFoundError`, and shell comments describing what `release.yml` passes to them.
//!
//! `cargo xtask scripts` parses those files, so they look fine: a script that parses and a script
//! that can run are not the same claim. This test makes the difference visible.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

fn repository_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().expect("xtask has a parent").to_path_buf()
}

/// Workflow file names named in `packaging/`, as `<name>.yml`.
fn workflows_packaging_reads(root: &Path) -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    let mut stack = vec![root.join("packaging")];
    while let Some(path) = stack.pop() {
        if path.is_dir() {
            for entry in std::fs::read_dir(&path).expect("packaging directory") {
                stack.push(entry.expect("packaging entry").path());
            }
            continue;
        }
        let Ok(text) = std::fs::read_to_string(&path) else { continue };
        for (at, _) in text.match_indices(".yml") {
            let start = text[..at].rfind(|c: char| !(c.is_alphanumeric() || c == '-' || c == '_')).map_or(0, |i| i + 1);
            let name = &text[start..at];
            // Only the ones read out of the workflows directory, not a flatpak manifest or a
            // name a script builds for a file it writes itself.
            if !name.is_empty() && text[..start].contains(".github/workflows") {
                found.insert(format!("{name}.yml"));
            }
        }
    }
    found
}

/// The workflows packaging reads and this repository does not have.
///
/// This is a record of a gap, not permission for it. The import deleted upstream's workflows and
/// kept the packaging code that drives them, so the release pipeline is eight files of nothing.
/// Until they are written, this list pins the damage: adding a ninth dangling reference fails,
/// and so does writing one of these eight without striking it off.
const MISSING_ON_PURPOSE: &[&str] = &[
    "extra.yml",
    "nightly-dispatch.yml",
    "nightly-release.yml",
    "nightly-sign.yml",
    "nightly-unsigned.yml",
    "nightly.yml",
    "packaging-lint.yml",
    "release.yml",
];

#[test]
fn packaging_reads_no_workflow_that_is_missing_unexpectedly() {
    let root = repository_root();
    let directory = root.join(".github/workflows");
    let missing: Vec<String> = workflows_packaging_reads(&root).into_iter().filter(|name| !directory.join(name).exists()).collect();
    let expected: Vec<String> = MISSING_ON_PURPOSE.iter().map(|s| (*s).to_string()).collect();
    assert_eq!(
        missing, expected,
        "the packaging scripts' dangling workflow references changed.\n\
         A name that appeared: something new reads a workflow that was never written.\n\
         A name that went away: write it off this list, the gap is one file smaller.\n\
         See docs/known-issues.md."
    );
}

#[test]
fn the_release_pipeline_is_still_missing() {
    let directory = repository_root().join(".github/workflows");
    let present: Vec<String> = std::fs::read_dir(&directory)
        .expect("workflows directory")
        .map(|e| e.expect("workflow entry").file_name().to_string_lossy().into_owned())
        .collect();
    assert!(present.contains(&"ci.yml".to_string()), "the gate workflow is gone, which is worse than the missing release pipeline");
    // Not an assertion that this is acceptable: a reader of this file should see the number.
    assert_eq!(MISSING_ON_PURPOSE.len(), 8, "update docs/known-issues.md with the new count");
}
