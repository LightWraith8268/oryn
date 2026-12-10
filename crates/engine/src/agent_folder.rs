//! Where agents open and save files when the person set no folder of their own.
//!
//! The application's own default folder, in one place: the window's agent panel
//! (`oryn_deck_ui_egui::agents`) and the MCP server (`oryn_deck_mcp::agents`) both answer with it,
//! and they must answer the same.
//!
//! This replaces the helper inherited from the application Oryn Deck was forked from. That one
//! builds its own product's folder, and refuses any application name that is not a single plain
//! path component — ASCII letters, digits, `-` and `_` only. [`APP_NAME`] has a space in it, so it
//! returned `None` for this application and Oryn Deck shipped with no default agent folder at all:
//! an agent whose folders the person had not set by hand was refused outright, while the source
//! said it would get this folder.

#[cfg(not(target_arch = "wasm32"))]
use std::path::PathBuf;

/// The application's name, in messages and in its default agent folder.
pub const APP_NAME: &str = "Oryn Deck";

/// The folders under Documents holding every Oryn application's default agent folder.
#[cfg(not(target_arch = "wasm32"))]
const DEFAULT_FOLDER_PARENTS: [&str; 2] = ["Oryn", "Agents"];

/// This application's default agent folder, `Documents/Oryn/Agents/Oryn Deck`. `None` only when
/// the system names neither a Documents folder nor a home folder. Doesn't touch the disk.
#[cfg(not(target_arch = "wasm32"))]
pub fn default_folder() -> Option<PathBuf> {
    default_folder_in(dirs::document_dir(), dirs::home_dir())
}

/// In a browser there is no Documents folder to default to, so there is no default folder: the
/// person's own settings are the only source, as they are on a desktop with neither folder.
#[cfg(target_arch = "wasm32")]
pub fn default_folder() -> Option<std::path::PathBuf> {
    None
}

/// [`default_folder`] for these system folders: Documents, otherwise `<home>/Documents` (Linux
/// without an XDG Documents folder). A relative folder names no fixed place and is ignored.
///
/// [`APP_NAME`] is a constant of ours rather than a name read from anywhere, so there is nothing
/// here to validate: it is one path component by construction, and a space is an ordinary
/// character in a folder name on every desktop this ships to.
#[cfg(not(target_arch = "wasm32"))]
fn default_folder_in(documents: Option<PathBuf>, home: Option<PathBuf>) -> Option<PathBuf> {
    let documents = documents.filter(|d| d.is_absolute()).or_else(|| home.filter(|h| h.is_absolute()).map(|h| h.join("Documents")))?;
    Some(DEFAULT_FOLDER_PARENTS.iter().fold(documents, |path, part| path.join(part)).join(APP_NAME))
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    /// An absolute path as the system running the test spells one: `/documents` is relative on
    /// Windows, which reads no drive in it. Built rather than read, so the test asks the disk
    /// nothing and cannot fail for want of a working directory.
    fn absolute(name: &str) -> PathBuf {
        if cfg!(windows) { PathBuf::from(r"C:\") } else { PathBuf::from("/") }.join(name)
    }

    /// The application shipped with no default agent folder at all, because the inherited helper
    /// refuses a name with a space in it and the rebrand put one in ours. Nothing compiled broke,
    /// which is why it survived.
    #[test]
    fn the_application_has_a_default_agent_folder() {
        let folder = default_folder().expect("a system with a Documents or home folder has one");
        assert!(folder.ends_with(APP_NAME), "the folder is the application's own: {folder:?}");
    }

    /// The folder is in our own place, not in the one belonging to the application this was forked
    /// from, whose name the inherited helper would have put in our users' Documents folder.
    #[test]
    fn the_default_agent_folder_is_under_our_own_name() {
        let documents = absolute("documents");
        let folder = default_folder_in(Some(documents.clone()), None).expect("an absolute Documents folder gives one");
        assert_eq!(folder, documents.join("Oryn").join("Agents").join(APP_NAME));
    }

    /// Linux without an XDG Documents folder: the home folder stands in for it.
    #[test]
    fn without_a_documents_folder_the_home_folder_stands_in() {
        let home = absolute("home");
        let folder = default_folder_in(None, Some(home.clone())).expect("an absolute home folder gives one");
        assert_eq!(folder, home.join("Documents").join("Oryn").join("Agents").join(APP_NAME));
    }

    /// A relative folder names no fixed place, so it is no better than none.
    #[test]
    fn a_relative_system_folder_is_refused() {
        assert_eq!(default_folder_in(Some("documents".into()), None), None);
        assert_eq!(default_folder_in(None, None), None);
    }
}
