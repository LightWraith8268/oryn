//! Repository license-hygiene check: the outbound license layer must be present.

use std::path::Path;

/// Files the repository must carry for the outbound license to be meaningful.
pub const REQUIRED: [&str; 3] = ["LICENSE-GPL", "LICENSE-AGPL", "NOTICE.oryn"];

/// `Err` lists every required license file that is missing or empty.
///
/// Empty counts as missing: a zero-byte `LICENSE-GPL` grants nothing, and is a
/// failure mode that a plain existence check waves through.
pub fn check_licenses(root: &Path) -> Result<(), Vec<String>> {
    let mut errors = Vec::new();

    for name in REQUIRED {
        let path = root.join(name);
        match std::fs::metadata(&path) {
            Err(_) => errors.push(format!("{name}: missing")),
            Ok(meta) if meta.len() == 0 => errors.push(format!("{name}: present but empty")),
            Ok(_) => {}
        }
    }

    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_required_license_file_is_reported() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("LICENSE-GPL"), "gpl").unwrap();
        let errors = check_licenses(dir.path()).unwrap_err();
        assert!(errors.iter().any(|e| e.contains("LICENSE-AGPL")));
        assert!(errors.iter().any(|e| e.contains("NOTICE.oryn")));
    }

    #[test]
    fn complete_license_set_passes() {
        let dir = tempfile::tempdir().unwrap();
        for f in REQUIRED {
            std::fs::write(dir.path().join(f), "x").unwrap();
        }
        assert!(check_licenses(dir.path()).is_ok());
    }

    #[test]
    fn empty_license_file_is_reported_as_missing() {
        let dir = tempfile::tempdir().unwrap();
        for f in REQUIRED {
            std::fs::write(dir.path().join(f), "").unwrap();
        }
        let errors = check_licenses(dir.path()).unwrap_err();
        assert_eq!(errors.len(), 3);
    }
}
