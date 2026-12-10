//! Pure content rewriting. No filesystem access lives in this module.

/// The rebranding rules for one app, loaded from a manifest.
#[derive(Debug, Clone, Default)]
pub struct Rules {
    /// Replacements applied to file *contents*, longest match first.
    pub tokens: Vec<(String, String)>,
    /// Replacements applied to file *paths*. Falls back to `tokens` when empty,
    /// and exists because a display-name replacement may contain a space that
    /// must never reach a filename.
    pub path_tokens: Vec<(String, String)>,
    /// Literals that must survive verbatim, applied before every other rule.
    /// Upstream URLs and pinned revisions live here: rewriting them breaks the
    /// build and erases provenance the licenses require us to keep.
    pub protected: Vec<String>,
    /// Literals that may survive in product source even though they contain a
    /// forbidden token, because they name a *format we read*, not a brand we
    /// use. Oryn Deck opens documents written by the application it was forked
    /// from, exactly as it opens `.pptx`.
    ///
    /// Unlike `protected`, these are not parked during a rewrite: a fresh
    /// import must still rename the document extension. This list only tells
    /// the gate that the literal is allowed to be there afterwards.
    pub scan_allow: Vec<String>,
    /// Globs for files that belong to Oryn rather than to the import: our
    /// outbound notice, the provenance record, the site, and the rebrand tool
    /// with its manifest.
    ///
    /// These are never rewritten, never renamed and never scanned. They are
    /// already in Oryn's voice, so every upstream name in them is deliberate:
    /// a trademark disclaimer, a provenance record, or a rule listing the very
    /// tokens being removed. Rewriting them corrupts them — the manifest in
    /// particular collapses into `"oryn-deck" = "oryn-deck"` and a forbidden
    /// list of Oryn's own names.
    ///
    /// Distinct from immutable, which means an inherited licence we are not
    /// permitted to alter. These are ours; we simply do not want them touched.
    pub ours: Vec<String>,
    /// Build-cfg and environment identifiers, renamed as a matched set before
    /// the general tokens so a partial match cannot corrupt them.
    pub cfg_pairs: Vec<(String, String)>,
    /// Tokens that must not survive anywhere. The residual scan gate uses these.
    pub forbidden: Vec<String>,
}

const SENTINEL: char = '\u{0}';

/// Replace every rule in `rules` within `content`, protecting the protected
/// literals. Order is load-bearing and pinned by the tests: protect, then
/// cfg pairs, then general tokens longest-first, then restore.
pub fn rewrite(content: &str, rules: &Rules) -> String {
    rewrite_with(content, rules, &rules.tokens)
}

/// As [`rewrite`], but for paths: uses `path_tokens` when the manifest supplies
/// them so that no replacement can introduce a space into a filename.
pub fn rewrite_path(path: &str, rules: &Rules) -> String {
    let tokens = if rules.path_tokens.is_empty() {
        &rules.tokens
    } else {
        &rules.path_tokens
    };
    rewrite_with(path, rules, tokens)
}

fn rewrite_with(input: &str, rules: &Rules, tokens: &[(String, String)]) -> String {
    let mut out = input.to_string();

    // 1. Park protected literals behind a sentinel no source file contains.
    let mut parked: Vec<String> = Vec::new();
    for literal in &rules.protected {
        if out.contains(literal.as_str()) {
            let key = format!("{SENTINEL}{}{SENTINEL}", parked.len());
            out = out.replace(literal.as_str(), &key);
            parked.push(literal.clone());
        }
    }

    // 2. Build-cfg identifiers, as a matched set.
    for (from, to) in &rules.cfg_pairs {
        out = out.replace(from.as_str(), to.as_str());
    }

    // 3. General tokens, longest first so a specific rule beats a prefix of it.
    let mut ordered: Vec<&(String, String)> = tokens.iter().collect();
    ordered.sort_by(|a, b| b.0.len().cmp(&a.0.len()));
    for (from, to) in ordered {
        out = out.replace(from.as_str(), to.as_str());
    }

    // 4. Restore.
    for (i, literal) in parked.iter().enumerate() {
        out = out.replace(&format!("{SENTINEL}{i}{SENTINEL}"), literal);
    }

    out
}

/// Whether `bytes` may be rewritten as text. Icons, fonts, model weights and
/// compressed fixtures all contain the byte sequences we rewrite; editing them
/// as text destroys the file.
pub fn is_text(bytes: &[u8]) -> bool {
    let window = &bytes[..bytes.len().min(8192)];
    if window.contains(&0) {
        return false;
    }
    std::str::from_utf8(bytes).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn deck_rules() -> Rules {
        Rules {
            tokens: vec![
                ("DeckCraft".into(), "Oryn Deck".into()),
                ("DECKCRAFT".into(), "ORYN_DECK".into()),
                ("deckcraft".into(), "oryn-deck".into()),
                ("ai.storyteller.deckcraft".into(), "com.orynapps.oryn-deck".into()),
            ],
            path_tokens: vec![],
            protected: vec!["https://github.com/storytold/deckcraft".into()],
            cfg_pairs: vec![("deckcraft_nightly_v1".into(), "oryn_deck_nightly_v1".into())],
            forbidden: vec![],
            ours: vec![],
            scan_allow: vec![],
        }
    }

    /// Rust's struct-update syntax puts two dots in front of an identifier, so
    /// `..deckcraft_geom::Xfrm` contains the literal `.deckcraft`. The file
    /// extension rule and the crate-identifier rule are both ten characters
    /// long, so longest-match-first cannot separate them, and the extension
    /// rule won: the result was `..oryndeck_geom`, which does not compile.
    /// The crate-identifier rule therefore runs in the earlier pass.
    #[test]
    fn struct_update_syntax_is_not_eaten_by_the_extension_rule() {
        let mut rules = deck_rules();
        rules.tokens.push((".deckcraft".into(), ".oryndeck".into()));
        rules
            .cfg_pairs
            .push(("deckcraft_".into(), "oryn_deck_".into()));

        assert_eq!(
            rewrite("Xfrm { flip_v, ..deckcraft_geom::Xfrm::new(x, y) }", &rules),
            "Xfrm { flip_v, ..oryn_deck_geom::Xfrm::new(x, y) }"
        );
    }

    #[test]
    fn document_extension_still_moves() {
        let mut rules = deck_rules();
        rules.tokens.push((".deckcraft".into(), ".oryndeck".into()));
        rules
            .cfg_pairs
            .push(("deckcraft_".into(), "oryn_deck_".into()));

        assert_eq!(
            rewrite("const EXT: &str = \".deckcraft\";", &rules),
            "const EXT: &str = \".oryndeck\";"
        );
    }

    #[test]
    fn display_name_is_rewritten() {
        assert_eq!(
            rewrite("pub const APP_NAME: &str = \"DeckCraft\";", &deck_rules()),
            "pub const APP_NAME: &str = \"Oryn Deck\";"
        );
    }

    #[test]
    fn app_id_wins_over_shorter_token() {
        assert_eq!(
            rewrite("ai.storyteller.deckcraft.desktop", &deck_rules()),
            "com.orynapps.oryn-deck.desktop"
        );
    }

    #[test]
    fn protected_upstream_url_survives_verbatim() {
        let input = "see https://github.com/storytold/deckcraft for upstream";
        assert_eq!(rewrite(input, &deck_rules()), input);
    }

    #[test]
    fn cfg_token_renames_as_matched_set() {
        let out = rewrite("#[cfg(deckcraft_nightly_v1)]", &deck_rules());
        assert_eq!(out, "#[cfg(oryn_deck_nightly_v1)]");
        assert!(!out.contains("oryn-deck_nightly"));
    }

    #[test]
    fn env_var_prefix_is_rewritten() {
        assert_eq!(rewrite("DECKCRAFT_CONFIG_DIR", &deck_rules()), "ORYN_DECK_CONFIG_DIR");
    }

    #[test]
    fn path_tokens_keep_filenames_free_of_spaces() {
        let mut rules = deck_rules();
        rules.path_tokens = vec![
            ("DeckCraft".into(), "OrynDeck".into()),
            ("deckcraft".into(), "oryn-deck".into()),
        ];
        assert_eq!(
            rewrite_path("docs/DeckCraft-notes.md", &rules),
            "docs/OrynDeck-notes.md"
        );
        assert!(!rewrite_path("docs/DeckCraft-notes.md", &rules).contains(' '));
    }

    #[test]
    fn binary_content_is_not_text() {
        assert!(!is_text(&[0x89, 0x50, 0x4E, 0x47, 0x00, 0x00]));
        assert!(is_text(b"plain deckcraft text"));
    }

    #[test]
    fn unchanged_content_is_returned_untouched() {
        let input = "nothing to see here";
        assert_eq!(rewrite(input, &deck_rules()), input);
    }
}
