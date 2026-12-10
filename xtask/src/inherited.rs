//! Guards the one thing an agent or a reader has to be able to trust about `docs/`: which files
//! came with the code and which are ours.
//!
//! Fourteen documents arrived in the import commit. They describe this code accurately, but their
//! issue numbers point at the original project's tracker, where #1 means something else, and
//! their dates and estimates are the original team's. Each carries a banner saying so, and
//! `docs/inherited-documents.md` lists them. Nothing kept the banner, the list and the rules file
//! in step: AGENTS.md said eleven documents and about 180 references where the list said twelve, and both
//! had missed two,
//! and the list's own per-file numbers could not be reproduced.

/// The banner every inherited document carries on its first lines.
const BANNER: &str = "> **Inherited document.**";

/// The list that names them.
const LIST: &str = include_str!("../../docs/inherited-documents.md");

/// The rules file that tells an agent the same thing in one paragraph.
const RULES: &str = include_str!("../../AGENTS.md");

/// The documents named in the list's table, in the order they appear there.
fn listed_documents(list: &str) -> Vec<String> {
    list.lines()
        .filter(|line| line.starts_with("| `"))
        .filter_map(|line| line.split('`').nth(1).map(str::to_owned))
        .filter(|name| name.ends_with(".md"))
        .collect()
}

/// The reference count the list's table gives for each document.
fn listed_counts(list: &str) -> Vec<usize> {
    list.lines().filter(|line| line.starts_with("| `")).filter_map(|line| line.rsplit('|').nth(1).and_then(|cell| cell.trim().parse().ok())).collect()
}

/// Occurrences of `#NNN` in `text`, the measure the list's table states.
fn reference_count(text: &str) -> usize {
    let bytes = text.as_bytes();
    let mut count = 0;
    let mut index = 0;
    while let Some(at) = bytes[index..].iter().position(|b| *b == b'#') {
        let start = index + at + 1;
        if bytes.get(start).is_some_and(u8::is_ascii_digit) {
            count += 1;
        }
        index = start;
        if index >= bytes.len() {
            break;
        }
    }
    count
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::{Path, PathBuf};

    fn docs() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).parent().expect("the workspace root").join("docs")
    }

    fn read(name: &str) -> String {
        std::fs::read_to_string(docs().join(name)).unwrap_or_else(|e| panic!("docs/{name}: {e}"))
    }

    /// Every document the list names exists and says on its own face that it was inherited. A
    /// reader who opens one directly never sees the list.
    #[test]
    fn every_listed_document_carries_the_banner() {
        let listed = listed_documents(LIST);
        assert!(listed.len() > 5, "the list's table was not read: {listed:?}");
        for name in listed {
            let text = read(&name);
            assert!(text.contains(BANNER), "docs/{name} is listed as inherited and does not say so");
        }
    }

    /// And the other way round: a document that says it was inherited has to be in the list.
    /// Forking a second application brings more of them, and the list is where an agent looks.
    #[test]
    fn every_banner_is_in_the_list() {
        let listed = listed_documents(LIST);
        for entry in std::fs::read_dir(docs()).expect("docs/") {
            let path = entry.expect("a directory entry").path();
            let Some(name) = path.file_name().and_then(|n| n.to_str()).map(str::to_owned) else { continue };
            if !name.ends_with(".md") || !std::fs::read_to_string(&path).is_ok_and(|t| t.contains(BANNER)) {
                continue;
            }
            assert!(listed.contains(&name), "docs/{name} carries the inherited banner and is not in docs/inherited-documents.md");
        }
    }

    /// The table's per-file numbers, and the one number the rules file quotes, have to be the
    /// ones the stated command produces. Both were wrong before this test existed.
    #[test]
    fn the_reference_counts_are_the_counts() {
        let listed = listed_documents(LIST);
        let claimed = listed_counts(LIST);
        assert_eq!(listed.len(), claimed.len(), "the table has a row whose count could not be read");
        let mut total = 0;
        for (name, claim) in listed.iter().zip(&claimed) {
            let counted = reference_count(&read(name));
            assert_eq!(counted, *claim, "docs/{name} has {counted} `#NNN` references and the table says {claim}");
            total += counted;
        }
        assert!(
            RULES.contains(&format!("They hold {total} `#NNN` refs")),
            "AGENTS.md does not say {total}, which is what the inherited documents hold"
        );
    }
}
