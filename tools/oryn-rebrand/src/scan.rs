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
pub fn scan_residual(
    entries: &[(PathBuf, Vec<u8>)],
    forbidden: &[String],
    protected: &[String],
) -> Vec<Finding> {
    let mut findings = Vec::new();

    for (path, bytes) in entries {
        if is_immutable(path) || !is_text(bytes) {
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
        let f = scan_residual(&entries, &forbidden(), &[]);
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
        assert!(scan_residual(&entries, &forbidden(), &[]).is_empty());
    }

    #[test]
    fn binary_files_are_not_scanned_for_text_marks() {
        let entries = vec![(
            PathBuf::from("assets/icon.png"),
            [&[0x89u8, 0x50][..], b"artcraft"].concat(),
        )];
        assert!(scan_residual(&entries, &forbidden(), &[]).is_empty());
    }

    #[test]
    fn clean_tree_yields_no_findings() {
        let entries = vec![(PathBuf::from("src/lib.rs"), b"Oryn Deck\n".to_vec())];
        assert!(scan_residual(&entries, &forbidden(), &[]).is_empty());
    }

    #[test]
    fn line_numbers_are_one_based_and_accurate() {
        let entries = vec![(
            PathBuf::from("a.rs"),
            b"clean\nclean\nai.storyteller.deck\n".to_vec(),
        )];
        let f = scan_residual(&entries, &forbidden(), &[]);
        assert_eq!(f.len(), 1);
        assert_eq!(f[0].line, 3);
    }
}
