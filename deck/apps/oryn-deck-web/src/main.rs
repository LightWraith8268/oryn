//! Oryn Deck in the browser.
//!
//! Runs the same [`oryn_deck_ui_egui::SlideApp`] as the desktop app through eframe's web
//! runner (wgpu: WebGPU where available, WebGL2 otherwise). Build with `trunk build --release`
//! from this directory (output in `dist/web`).
//!
//! Differences from the desktop app:
//! - no TCP control channel (browsers can't listen on sockets);
//! - pickers, saves and drops use the framework's browser services, which read files asynchronously;
//! - Save and Export reach the framing page through `Files` when hosted, or use browser saves;
//! - preferences are not persisted.
//!
//! URL query flags: `?webgl` forces the WebGL2 backend instead of WebGPU; `?blank` starts with an
//! empty presentation instead of the sample deck; `?show` starts the slide show.
//! `?host=parent` (inside an `<iframe>`) talks to a same-origin parent page instead: it sends the
//! presentation to open and stores what Oryn Deck saves (`host`), and `&author=` names the user
//! for comments.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]
#![forbid(unsafe_code)]

#[cfg(any(target_arch = "wasm32", test))]
mod api;
#[cfg(target_arch = "wasm32")]
mod host;
#[cfg(target_arch = "wasm32")]
mod presenter;
#[cfg(target_arch = "wasm32")]
mod web;

#[cfg(target_arch = "wasm32")]
fn main() {
    web::start();
}

#[cfg(not(target_arch = "wasm32"))]
fn main() {
    eprintln!("oryn-deck-web only runs in the browser: build it with `trunk build --release` in apps/oryn-deck-web");
}

/// Where the browser build is written, and whether anything downstream can find it.
///
/// `Trunk.toml` names the output directory relative to this crate, so moving the
/// application moves the build with it unless that line is updated. When the
/// applications moved below `deck/`, `../../dist/web` stopped meaning the
/// repository root and started meaning `deck/dist/web`: `.gitignore` ignores
/// `/dist` anchored at the root, so a 163 MB build would have been committed,
/// and `packaging/web/package.sh` zips `$ROOT/dist/web`, so the release archive
/// would have been built from stale output or from nothing. Nine gate steps
/// passed on it, because `cargo xtask wasm` type-checks the target and never
/// runs trunk.
#[cfg(test)]
mod build_output_tests {
    use std::path::{Path, PathBuf};

    fn crate_dir() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
    }

    /// The repository root, reached from this crate: `<root>/deck/apps/oryn-deck-web`.
    fn repository_root() -> PathBuf {
        crate_dir().join("..").join("..").join("..")
    }

    fn configured_dist() -> String {
        let text = std::fs::read_to_string(crate_dir().join("Trunk.toml")).expect("Trunk.toml is part of this crate");
        let line = text.lines().find_map(|l| l.trim().strip_prefix("dist")).expect("Trunk.toml sets a dist directory");
        line.trim_start_matches([' ', '=']).trim().trim_matches('"').to_owned()
    }

    /// Resolves `..` without touching the disk, so this holds before anything is built.
    fn normalized(path: &Path) -> PathBuf {
        let mut out = PathBuf::new();
        for part in path.components() {
            match part {
                std::path::Component::ParentDir => {
                    out.pop();
                }
                std::path::Component::CurDir => {}
                other => out.push(other),
            }
        }
        out
    }

    #[test]
    fn the_browser_build_is_written_to_the_repositorys_own_dist_directory() {
        let configured = normalized(&crate_dir().join(configured_dist()));
        let expected = normalized(&repository_root().join("dist").join("web"));
        assert_eq!(
            configured, expected,
            "Trunk.toml writes the build outside the repository root's dist/, where .gitignore does not cover it \
             and packaging/web/package.sh does not look for it"
        );
    }

    #[test]
    fn the_build_directory_is_the_one_the_packaging_script_zips() {
        let script = std::fs::read_to_string(repository_root().join("packaging/web/package.sh"))
            .expect("the browser packaging script is part of this repository");
        assert!(script.contains("$ROOT/dist/web"), "the packaging script no longer zips dist/web; Trunk.toml and this test say it should");
        assert!(
            script.contains(&format!(
                "$ROOT/{}",
                crate_dir().file_name().and_then(|n| n.to_str()).map(|n| format!("deck/apps/{n}")).expect("a crate directory")
            )),
            "the packaging script builds from a path this crate no longer sits at"
        );
    }
}
