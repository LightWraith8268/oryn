//! Pure planning: a tree plus rules becomes a list of changes. No I/O here.

use crate::content::{is_text, rewrite, rewrite_path, Rules};
use crate::rules::is_immutable;
use std::path::{Path, PathBuf};

#[derive(Debug, Default, PartialEq, Eq)]
pub struct RebrandPlan {
    /// `(from, to)`, both repository-relative with `/` separators.
    pub renames: Vec<(PathBuf, PathBuf)>,
    /// Files whose contents change.
    pub edits: Vec<PathBuf>,
    /// Files removed outright — trademarked brand assets.
    pub deletions: Vec<PathBuf>,
}

/// Normalise to forward slashes so globs and tests behave the same on Windows.
pub fn norm(p: &Path) -> String {
    p.to_string_lossy().replace('\\', "/")
}

/// Decide what happens to every entry.
///
/// Order of precedence, pinned by the tests:
/// 1. matches a delete glob  -> deletion, and nothing else
/// 2. ours                   -> untouched entirely; the file is not from the import
/// 3. immutable              -> untouched entirely, not even renamed
/// 4. path contains a token  -> rename
/// 5. text and content moves -> edit
pub fn build_plan(
    entries: &[(PathBuf, Vec<u8>)],
    rules: &Rules,
    delete_globs: &[String],
) -> RebrandPlan {
    let patterns: Vec<glob::Pattern> = delete_globs
        .iter()
        .filter_map(|g| glob::Pattern::new(g).ok())
        .collect();
    let ours: Vec<glob::Pattern> = rules
        .ours
        .iter()
        .filter_map(|g| glob::Pattern::new(g).ok())
        .collect();

    let mut plan = RebrandPlan::default();

    for (path, bytes) in entries {
        let rel = norm(path);

        if patterns.iter().any(|p| p.matches(&rel)) {
            plan.deletions.push(path.clone());
            continue;
        }

        // Ours, not the import's. Every upstream name inside is deliberate.
        if ours.iter().any(|pat| pat.matches(&rel)) {
            continue;
        }

        if is_immutable(path) {
            continue;
        }

        let renamed = rewrite_path(&rel, rules);
        if renamed != rel {
            plan.renames.push((path.clone(), PathBuf::from(renamed)));
        }

        if is_text(bytes) {
            // `is_text` already proved this is UTF-8.
            let text = std::str::from_utf8(bytes).unwrap_or_default();
            if rewrite(text, rules) != text {
                plan.edits.push(path.clone());
            }
        }
    }

    plan
}

#[cfg(test)]
mod tests {
    use super::*;

    fn deck_rules() -> Rules {
        Rules {
            tokens: vec![
                ("DeckCraft".into(), "Oryn Deck".into()),
                ("deckcraft".into(), "oryn-deck".into()),
            ],
            path_tokens: vec![("deckcraft".into(), "oryn-deck".into())],
            protected: vec![],
            cfg_pairs: vec![],
            forbidden: vec![],
            ours: vec![],
            scan_allow: vec![],
        }
    }

    /// The rebrand runs from inside the repository it rewrites, so its own
    /// manifest is a file in the tree. Rewriting it turns every rule into an
    /// identity (`"oryn-deck" = "oryn-deck"`) and turns the forbidden list into
    /// a list of Oryn's own names, which then fails the gate against the whole
    /// project. The tool must leave everything that is ours alone.
    /// Running `apply` twice is how this tree lost its agent rules once: the
    /// second run had nothing to rename and deleted the files the first run's
    /// `delete_globs` named, which by then were ours.
    #[test]
    fn a_tree_that_still_names_upstream_is_a_fresh_import() {
        let entries = vec![(PathBuf::from("src/main.rs"), b"// DeckCraft\n".to_vec())];
        assert!(looks_unrebranded(&entries, &["DeckCraft".to_string()], &[], &[]));
    }

    /// A protected upstream URL is not an unfinished rename. Counting it made
    /// the guard pass a finished tree straight through to `apply`, which then
    /// deleted this repository's agent rules and CI workflow.
    #[test]
    fn a_protected_upstream_url_does_not_make_a_finished_tree_look_fresh() {
        let entries = vec![(
            PathBuf::from("Cargo.toml"),
            b"craft = { git = \"https://github.com/storytold/craft-libs\" }\n".to_vec(),
        )];
        let allowed = vec!["https://github.com/storytold/craft-libs".to_string()];
        assert!(!looks_unrebranded(&entries, &["storytold".to_string()], &allowed, &[]));
    }

    #[test]
    fn a_tree_with_no_mark_left_has_already_been_rebranded() {
        let entries = vec![(PathBuf::from("src/main.rs"), b"// Oryn Deck\n".to_vec())];
        assert!(!looks_unrebranded(&entries, &["DeckCraft".to_string()], &[], &[]));
    }

    /// Our own files name upstream on purpose, and must not make a finished
    /// tree look like one the rebrand has never touched.
    #[test]
    fn our_own_files_do_not_make_a_finished_tree_look_fresh() {
        let entries = vec![(PathBuf::from("docs/upstream.md"), b"forked from DeckCraft\n".to_vec())];
        assert!(!looks_unrebranded(&entries, &["DeckCraft".to_string()], &[], &["docs/upstream.md".to_string()]));
    }

    #[test]
    fn our_own_files_are_never_edited_or_renamed() {
        let mut rules = deck_rules();
        rules.ours = vec!["manifests/**".into(), "tools/**".into()];

        let entries = vec![
            (
                PathBuf::from("manifests/oryn-deck.toml"),
                b"\"deckcraft\" = \"oryn-deck\"\n".to_vec(),
            ),
            (
                PathBuf::from("tools/oryn-rebrand/src/deckcraft_notes.rs"),
                b"// DeckCraft is the first import\n".to_vec(),
            ),
        ];

        let plan = build_plan(&entries, &rules, &[]);
        assert!(plan.edits.is_empty(), "ours must not be edited: {:?}", plan.edits);
        assert!(plan.renames.is_empty(), "ours must not be renamed: {:?}", plan.renames);
    }

    #[test]
    fn product_named_app_dir_is_renamed_but_subsystem_paths_are_not() {
        let entries = vec![
            (PathBuf::from("apps/deckcraft/src/main.rs"), b"x".to_vec()),
            (PathBuf::from("crates/model/src/lib.rs"), b"x".to_vec()),
        ];
        let plan = build_plan(&entries, &deck_rules(), &[]);
        assert!(plan.renames.iter().any(|(f, t)| f
            == Path::new("apps/deckcraft/src/main.rs")
            && t == Path::new("apps/oryn-deck/src/main.rs")));
        assert!(!plan
            .renames
            .iter()
            .any(|(f, _)| f == Path::new("crates/model/src/lib.rs")));
    }

    #[test]
    fn brand_assets_are_deleted_not_rebranded() {
        let entries = vec![(
            PathBuf::from("docs/brand/artcraft-logo.svg"),
            b"<svg/>".to_vec(),
        )];
        let plan = build_plan(&entries, &deck_rules(), &["docs/brand/**".into()]);
        assert_eq!(
            plan.deletions,
            vec![PathBuf::from("docs/brand/artcraft-logo.svg")]
        );
        assert!(plan.edits.is_empty());
        assert!(plan.renames.is_empty());
    }

    #[test]
    fn binary_file_is_renamed_but_never_edited() {
        let png = vec![0x89, 0x50, 0x4E, 0x47, 0x00];
        let entries = vec![(
            PathBuf::from("assets/app-icon/deckcraft-mark.png"),
            png,
        )];
        let plan = build_plan(&entries, &deck_rules(), &[]);
        assert!(plan
            .renames
            .iter()
            .any(|(_, t)| t == Path::new("assets/app-icon/oryn-deck-mark.png")));
        assert!(plan.edits.is_empty());
    }

    #[test]
    fn immutable_file_is_neither_edited_nor_renamed() {
        let entries = vec![(PathBuf::from("ATTRIBUTION.md"), b"deckcraft refs".to_vec())];
        let plan = build_plan(&entries, &deck_rules(), &[]);
        assert!(plan.edits.is_empty());
        assert!(plan.renames.is_empty());
    }

    #[test]
    fn file_needing_both_rename_and_edit_appears_in_both_lists() {
        let entries = vec![(
            PathBuf::from("apps/deckcraft/Cargo.toml"),
            b"name = \"deckcraft\"".to_vec(),
        )];
        let plan = build_plan(&entries, &deck_rules(), &[]);
        assert_eq!(plan.renames.len(), 1);
        assert_eq!(plan.edits.len(), 1);
    }
}

/// Whether `entries` still look like a fresh import rather than a tree the
/// rebrand has already been run on.
///
/// `apply` is one run per import. Run a second time on its own output it has
/// nothing left to rename, but it still obeys `delete_globs`, and by then
/// those paths hold Oryn's own files: the agent rules and the CI workflow are
/// deleted rather than upstream's. It also rewrites the literals `scan_allow`
/// permits, which are the legacy formats the application reads, because those
/// are deliberately not parked during a rewrite.
///
/// The question is the one the gate already answers, so it is asked the same
/// way: a tree with no residual mark is finished, and running `apply` on it
/// can only destroy work. Asking it any other way gets a different answer —
/// a first attempt here compared raw bytes and so counted the upstream URLs
/// the manifest protects, which made a finished tree look fresh.
pub fn looks_unrebranded(
    entries: &[(PathBuf, Vec<u8>)],
    forbidden: &[String],
    allowed: &[String],
    ours: &[String],
) -> bool {
    !crate::scan::scan_residual(entries, forbidden, allowed, ours).is_empty()
}
