//! Which files the rebrand must never touch, and how a manifest is loaded.

use crate::content::Rules;
use std::path::Path;

/// Files whose contents are legally immutable: the inherited licenses, the
/// upstream NOTICE and ATTRIBUTION, and every third-party license text.
///
/// Rewriting one of these is a license violation, not a rebrand. Apache-2.0
/// section 4 requires the notices to be carried through unchanged.
pub fn is_immutable(rel_path: &Path) -> bool {
    let p = rel_path.to_string_lossy().replace('\\', "/");

    if p.split('/').any(|seg| seg == "licenses") {
        return true;
    }

    let name = match rel_path.file_name() {
        Some(n) => n.to_string_lossy().to_string(),
        None => return false,
    };

    // Our own outbound notice is ours to edit; everything else matching these
    // prefixes came from upstream or a third party.
    if name == "NOTICE.oryn" {
        return false;
    }

    const PREFIXES: [&str; 5] = ["LICENSE", "LICENCE", "COPYING", "NOTICE", "ATTRIBUTION"];
    if PREFIXES.iter().any(|pre| name.starts_with(pre)) {
        return true;
    }

    // SIL Open Font License texts ship beside the fonts they cover.
    name.starts_with("OFL-") || name.starts_with("OFL.")
}

#[derive(Debug)]
pub enum ManifestError {
    Io(std::io::Error),
    Parse(String),
    Missing(&'static str),
}

impl std::fmt::Display for ManifestError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ManifestError::Io(e) => write!(f, "cannot read manifest: {e}"),
            ManifestError::Parse(e) => write!(f, "cannot parse manifest: {e}"),
            ManifestError::Missing(k) => write!(f, "manifest is missing required key: {k}"),
        }
    }
}

/// Load a manifest into [`Rules`] plus the glob set of paths to delete.
pub fn load_manifest(path: &Path) -> Result<(Rules, Vec<String>), ManifestError> {
    let text = std::fs::read_to_string(path).map_err(ManifestError::Io)?;
    let doc: toml::Value =
        toml::from_str(&text).map_err(|e| ManifestError::Parse(format!("{e}")))?;

    let pairs = |key: &'static str| -> Result<Vec<(String, String)>, ManifestError> {
        match doc.get(key) {
            None => Ok(Vec::new()),
            Some(toml::Value::Table(t)) => Ok(t
                .iter()
                .filter_map(|(k, v)| v.as_str().map(|s| (k.clone(), s.to_string())))
                .collect()),
            Some(_) => Err(ManifestError::Parse(format!("`{key}` must be a table"))),
        }
    };

    let strings = |key: &'static str| -> Vec<String> {
        doc.get(key)
            .and_then(|v| v.as_array())
            .map(|a| a.iter().filter_map(|v| v.as_str().map(String::from)).collect())
            .unwrap_or_default()
    };

    let tokens = pairs("tokens")?;
    if tokens.is_empty() {
        return Err(ManifestError::Missing("tokens"));
    }
    let forbidden = strings("forbidden");
    if forbidden.is_empty() {
        return Err(ManifestError::Missing("forbidden"));
    }

    Ok((
        Rules {
            tokens,
            path_tokens: pairs("path_tokens")?,
            protected: strings("protected"),
            cfg_pairs: pairs("cfg_pairs")?,
            forbidden,
            ours: strings("ours"),
            scan_allow: strings("scan_allow"),
        },
        strings("delete_globs"),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn license_and_attribution_files_are_immutable() {
        for p in [
            "LICENSE-MIT",
            "LICENSE-APACHE",
            "NOTICE",
            "ATTRIBUTION.md",
            "licenses/some-dep.txt",
            "assets/fonts/OFL-Inter.txt",
            "crates/algo/data/LICENSE-libfacedetection.txt",
        ] {
            assert!(is_immutable(Path::new(p)), "{p} must be immutable");
        }
    }

    #[test]
    fn source_files_are_mutable() {
        for p in [
            "crates/model/src/lib.rs",
            "apps/deckcraft/Cargo.toml",
            "README.md",
            "docs/architecture.md",
        ] {
            assert!(!is_immutable(Path::new(p)), "{p} must be mutable");
        }
    }

    #[test]
    fn our_own_notice_is_editable() {
        assert!(!is_immutable(Path::new("NOTICE.oryn")));
    }

    #[test]
    fn manifest_without_forbidden_list_is_rejected() {
        let dir = tempfile::tempdir().unwrap();
        let m = dir.path().join("m.toml");
        std::fs::write(&m, "[tokens]\n\"DeckCraft\" = \"Oryn Deck\"\n").unwrap();
        assert!(matches!(
            load_manifest(&m),
            Err(ManifestError::Missing("forbidden"))
        ));
    }

    #[test]
    fn manifest_round_trips_every_section() {
        let dir = tempfile::tempdir().unwrap();
        let m = dir.path().join("m.toml");
        std::fs::write(
            &m,
            r#"
protected = ["https://github.com/storytold/deckcraft"]
forbidden = ["ArtCraft"]
delete_globs = ["docs/brand/**"]
ours = ["tools/**"]

[tokens]
"DeckCraft" = "Oryn Deck"

[path_tokens]
"deckcraft" = "oryn-deck"

[cfg_pairs]
"deckcraft_nightly_v1" = "oryn_deck_nightly_v1"
"#,
        )
        .unwrap();
        let (rules, globs) = load_manifest(&m).unwrap();
        assert_eq!(rules.tokens.len(), 1);
        assert_eq!(rules.path_tokens.len(), 1);
        assert_eq!(rules.cfg_pairs.len(), 1);
        assert_eq!(rules.protected.len(), 1);
        assert_eq!(rules.forbidden, vec!["ArtCraft".to_string()]);
        assert_eq!(globs, vec!["docs/brand/**".to_string()]);
        assert_eq!(rules.ours, vec!["tools/**".to_string()]);
    }
}
