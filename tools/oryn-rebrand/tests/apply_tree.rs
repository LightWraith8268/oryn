//! End-to-end: a miniature upstream tree goes in, an Oryn tree comes out, and
//! the gate finds nothing. Uses the real `manifests/oryn-deck.toml`.

use oryn_rebrand::apply::{apply_plan, read_tree};
use oryn_rebrand::plan::build_plan;
use oryn_rebrand::rules::load_manifest;
use oryn_rebrand::scan::scan_residual;
use std::path::{Path, PathBuf};

fn manifest_path() -> PathBuf {
    // Tests run with the crate root as the working directory.
    PathBuf::from("../../manifests/oryn-deck.toml")
}

fn write(root: &Path, rel: &str, body: &[u8]) {
    let p = root.join(rel);
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(p, body).unwrap();
}

fn fixture() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();

    write(
        root,
        "apps/deckcraft/src/main.rs",
        b"const EXT: &str = \".deckcraft\";\nconst NAME: &str = \"DeckCraft\";\n",
    );
    write(
        root,
        "apps/deckcraft/Cargo.toml",
        b"[package]\nname = \"deckcraft\"\n",
    );
    write(
        root,
        "crates/model/src/lib.rs",
        b"//! deckcraft model\npub struct Deck;\n",
    );
    write(
        root,
        "packaging/linux/ai.storyteller.deckcraft.desktop",
        b"[Desktop Entry]\nName=DeckCraft\nExec=deckcraft\n",
    );
    write(root, "docs/brand/artcraft-logo.svg", b"<svg/>");
    write(root, "docs/brand/LICENSE-brand.txt", b"trademarked");
    write(
        root,
        "NOTICE",
        b"Copyright (c) 2026 ArtCraft Team and the DeckCraft contributors.\n",
    );
    write(root, "ATTRIBUTION.md", b"Inter font, from ArtCraft.\n");
    write(root, "assets/app-icon/deckcraft-mark.png", &[0x89, 0x50, 0x4E, 0x47, 0x00, b'a']);
    write(
        root,
        "Cargo.toml",
        b"craft = { git = \"https://github.com/storytold/craft-libs\", rev = \"82ae5969349f2f70175011e01983eea32e4ae905\" }\n",
    );
    write(root, ".coderabbit.yaml", b"reviews: true\n");
    write(
        root,
        "AGENTS.md",
        b"You MUST NOT read GPL, LGPL or AGPL source.\nGit dependencies SHOULD come only from storytold.\n",
    );
    write(root, "CLAUDE.md", b"@AGENTS.md\n");

    dir
}

#[test]
fn apply_then_scan_leaves_no_residual_marks() {
    let dir = fixture();
    let root = dir.path();
    let (rules, globs) = load_manifest(&manifest_path()).unwrap();

    let plan = build_plan(&read_tree(root).unwrap(), &rules, &globs);
    apply_plan(root, &plan, &rules).unwrap();

    let after = read_tree(root).unwrap();
    let findings = scan_residual(&after, &rules.forbidden, &rules.protected, &rules.ours);
    assert!(findings.is_empty(), "residual marks: {findings:#?}");
}

#[test]
fn product_paths_move_and_subsystem_paths_stay() {
    let dir = fixture();
    let root = dir.path();
    let (rules, globs) = load_manifest(&manifest_path()).unwrap();
    let plan = build_plan(&read_tree(root).unwrap(), &rules, &globs);
    apply_plan(root, &plan, &rules).unwrap();

    assert!(root.join("apps/oryn-deck/src/main.rs").exists());
    assert!(!root.join("apps/deckcraft").exists());
    assert!(root.join("crates/model/src/lib.rs").exists(), "crates/ paths must not move");
    assert!(root
        .join("packaging/linux/com.orynapps.oryn-deck.desktop")
        .exists());
}

#[test]
fn trademarked_assets_and_upstream_tooling_are_removed() {
    let dir = fixture();
    let root = dir.path();
    let (rules, globs) = load_manifest(&manifest_path()).unwrap();
    let plan = build_plan(&read_tree(root).unwrap(), &rules, &globs);
    apply_plan(root, &plan, &rules).unwrap();

    assert!(!root.join("docs/brand").exists(), "brand dir must be gone");
    assert!(!root.join(".coderabbit.yaml").exists());
}

/// The crate-identifier rule has to run before the general tokens, because the
/// file-extension rule `.deckcraft` is the same length and would otherwise eat
/// the second dot of Rust's struct-update syntax, turning `..deckcraft_geom`
/// into `..oryndeck_geom`. Placing it in `cfg_pairs` is what orders it first,
/// so the real manifest is asserted, not just the mechanism.
#[test]
fn crate_identifier_rule_runs_before_the_extension_rule() {
    let (rules, _) = load_manifest(&manifest_path()).unwrap();

    assert!(
        rules.cfg_pairs.iter().any(|(from, _)| from == "deckcraft_"),
        "`deckcraft_` must be in cfg_pairs, which runs first; found cfg_pairs: {:?}",
        rules.cfg_pairs
    );
    assert!(
        !rules.tokens.iter().any(|(from, _)| from == "deckcraft_"),
        "`deckcraft_` in tokens ties with `.deckcraft` on length and may lose"
    );
}

/// Upstream's agent rules bind agents to another organisation's review process
/// and forbid reading GPL source, which would forbid working on this project.
/// Rewriting their tokens would leave rules pointing at repositories that do
/// not exist, so they are deleted outright and replaced by Oryn's own.
#[test]
fn upstream_agent_governance_is_deleted_not_rewritten() {
    let dir = fixture();
    let root = dir.path();
    let (rules, globs) = load_manifest(&manifest_path()).unwrap();
    let plan = build_plan(&read_tree(root).unwrap(), &rules, &globs);
    apply_plan(root, &plan, &rules).unwrap();

    assert!(!root.join("AGENTS.md").exists(), "upstream AGENTS.md must be gone");
    assert!(!root.join("CLAUDE.md").exists(), "upstream CLAUDE.md must be gone");
}

#[test]
fn inherited_notices_survive_untouched() {
    let dir = fixture();
    let root = dir.path();
    let before = std::fs::read_to_string(root.join("NOTICE")).unwrap();
    let (rules, globs) = load_manifest(&manifest_path()).unwrap();
    let plan = build_plan(&read_tree(root).unwrap(), &rules, &globs);
    apply_plan(root, &plan, &rules).unwrap();

    let after = std::fs::read_to_string(root.join("NOTICE")).unwrap();
    assert_eq!(before, after, "upstream NOTICE must be carried through verbatim");
    assert!(root.join("ATTRIBUTION.md").exists());
}

#[test]
fn pinned_git_dependency_survives_verbatim() {
    let dir = fixture();
    let root = dir.path();
    let (rules, globs) = load_manifest(&manifest_path()).unwrap();
    let plan = build_plan(&read_tree(root).unwrap(), &rules, &globs);
    apply_plan(root, &plan, &rules).unwrap();

    let cargo = std::fs::read_to_string(root.join("Cargo.toml")).unwrap();
    assert!(cargo.contains("https://github.com/storytold/craft-libs"));
    assert!(cargo.contains("82ae5969349f2f70175011e01983eea32e4ae905"));
}

#[test]
fn binary_icon_is_renamed_and_its_bytes_are_intact() {
    let dir = fixture();
    let root = dir.path();
    let (rules, globs) = load_manifest(&manifest_path()).unwrap();
    let plan = build_plan(&read_tree(root).unwrap(), &rules, &globs);
    apply_plan(root, &plan, &rules).unwrap();

    let moved = root.join("assets/app-icon/oryn-deck-mark.png");
    assert!(moved.exists());
    assert_eq!(
        std::fs::read(moved).unwrap(),
        vec![0x89, 0x50, 0x4E, 0x47, 0x00, b'a'],
        "binary content must be byte-identical"
    );
}
