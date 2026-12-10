//! The gate. No forbidden mark may survive anywhere we are allowed to edit.

use crate::content::is_text;
use crate::plan::norm;
use crate::rules::is_immutable;
use std::path::PathBuf;

#[derive(Debug, PartialEq, Eq)]
pub struct Finding {
    pub path: PathBuf,
    pub token: String,
    /// 1-based.
    pub line: usize,
}

impl std::fmt::Display for Finding {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}:{}: {}", norm(&self.path), self.line, self.token)
    }
}

/// Report every surviving occurrence of a forbidden token.
///
/// Immutable files are exempt: upstream's own copyright and attribution lines
/// legitimately name ArtCraft, and must. Binary files are exempt because a
/// matching byte run in a PNG is not a brand mark. Protected literals are
/// stripped before judging, because they are provenance we are required to keep.
///
/// `exempt` covers a third case, which is ours rather than upstream's: files we
/// wrote that are *about* the fork. The trademark disclaimer on the licence
/// page, the provenance record, this tool and its manifest all have to name
/// ArtCraft to do their job. Without this, the gate would punish the honesty it
/// exists to enforce. The exemption is by glob and never covers product source.
pub fn scan_residual(
    entries: &[(PathBuf, Vec<u8>)],
    forbidden: &[String],
    protected: &[String],
    exempt: &[String],
) -> Vec<Finding> {
    let mut findings = Vec::new();
    let exempt_patterns: Vec<glob::Pattern> = exempt
        .iter()
        .filter_map(|g| glob::Pattern::new(g).ok())
        .collect();

    for (path, bytes) in entries {
        if is_immutable(path) || !is_text(bytes) {
            continue;
        }
        let rel = norm(path);
        if exempt_patterns.iter().any(|pat| pat.matches(&rel)) {
            continue;
        }
        let Ok(text) = std::str::from_utf8(bytes) else {
            continue;
        };
        for (i, line) in text.lines().enumerate() {
            // A protected literal is deliberately retained provenance (an
            // upstream URL, a pinned revision). Remove it before judging.
            let mut hay = line.to_string();
            for keep in protected {
                hay = hay.replace(keep.as_str(), "");
            }
            for token in forbidden {
                if hay.contains(token.as_str()) {
                    findings.push(Finding {
                        path: path.clone(),
                        token: token.clone(),
                        line: i + 1,
                    });
                }
            }
        }
    }

    findings
}

#[cfg(test)]
mod tests {
    use super::*;

    fn forbidden() -> Vec<String> {
        ["ArtCraft", "artcraft", "ai.storyteller", "DeckCraft"]
            .iter()
            .map(|s| s.to_string())
            .collect()
    }

    #[test]
    fn surviving_mark_in_source_is_a_finding() {
        let entries = vec![(
            PathBuf::from("crates/ui-egui/src/flavor.rs"),
            b"// made with DeckCraft\n".to_vec(),
        )];
        let f = scan_residual(&entries, &forbidden(), &[], &[]);
        assert_eq!(f.len(), 1);
        assert_eq!(f[0].token, "DeckCraft");
        assert_eq!(f[0].line, 1);
    }

    #[test]
    fn marks_inside_immutable_attribution_are_not_findings() {
        let entries = vec![(
            PathBuf::from("NOTICE"),
            b"Copyright (c) 2026 ArtCraft Team\n".to_vec(),
        )];
        assert!(scan_residual(&entries, &forbidden(), &[], &[]).is_empty());
    }

    #[test]
    fn binary_files_are_not_scanned_for_text_marks() {
        let entries = vec![(
            PathBuf::from("assets/icon.png"),
            [&[0x89u8, 0x50][..], b"artcraft"].concat(),
        )];
        assert!(scan_residual(&entries, &forbidden(), &[], &[]).is_empty());
    }

    /// A format we can read is not a brand we are using. Oryn Deck opens
    /// documents written by the application it was forked from, the same way
    /// it opens `.pptx`, and the extension has to appear in the source that
    /// recognises it.
    #[test]
    fn a_legacy_format_literal_is_allowed_to_survive() {
        let entries = vec![(
            PathBuf::from("crates/ui-egui/src/app/files.rs"),
            b"lower.ends_with(\".deckcraft\")\n".to_vec(),
        )];
        let allowed = vec![".deckcraft".to_string()];
        assert!(scan_residual(&entries, &forbidden(), &allowed, &[]).is_empty());
    }

    /// The allowance is the exact literal and nothing more: it must not excuse
    /// the bare product name sitting next to it.
    #[test]
    fn allowing_a_format_literal_does_not_excuse_the_product_name() {
        let entries = vec![(
            PathBuf::from("crates/ui-egui/src/about.rs"),
            b"// written by DeckCraft\n".to_vec(),
        )];
        let allowed = vec![".deckcraft".to_string()];
        assert_eq!(scan_residual(&entries, &forbidden(), &allowed, &[]).len(), 1);
    }

    #[test]
    fn our_own_attribution_prose_is_exempt() {
        // The licence page is required to say who the trademark belongs to.
        // Flagging it would make the honest thing fail the build.
        let entries = vec![(
            PathBuf::from("site/build.mjs"),
            b"ArtCraft is a trademark of the ArtCraft Team.\n".to_vec(),
        )];
        let exempt = vec!["site/**".to_string()];
        assert!(scan_residual(&entries, &forbidden(), &[], &exempt).is_empty());
    }

    #[test]
    fn the_rebrand_manifest_is_exempt_from_its_own_rules() {
        // The manifest lists every forbidden token by definition.
        let entries = vec![(
            PathBuf::from("manifests/oryn-deck.toml"),
            b"forbidden = [\"ArtCraft\"]\n".to_vec(),
        )];
        let exempt = vec!["manifests/**".to_string()];
        assert!(scan_residual(&entries, &forbidden(), &[], &exempt).is_empty());
    }

    #[test]
    fn exemption_does_not_leak_to_product_source() {
        // An exemption for our tooling must not excuse a mark in an app.
        let entries = vec![(
            PathBuf::from("crates/ui-egui/src/about.rs"),
            b"ArtCraft\n".to_vec(),
        )];
        let exempt = vec!["tools/**".to_string(), "site/**".to_string()];
        assert_eq!(scan_residual(&entries, &forbidden(), &[], &exempt).len(), 1);
    }

    #[test]
    fn clean_tree_yields_no_findings() {
        let entries = vec![(PathBuf::from("src/lib.rs"), b"Oryn Deck\n".to_vec())];
        assert!(scan_residual(&entries, &forbidden(), &[], &[]).is_empty());
    }

    #[test]
    fn line_numbers_are_one_based_and_accurate() {
        let entries = vec![(
            PathBuf::from("a.rs"),
            b"clean\nclean\nai.storyteller.deck\n".to_vec(),
        )];
        let f = scan_residual(&entries, &forbidden(), &[], &[]);
        assert_eq!(f.len(), 1);
        assert_eq!(f[0].line, 3);
    }
}
