# Oryn Fork-and-Rebrand Pipeline Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Build a repeatable, machine-verified pipeline that imports a `storytold/*craft` app into the Oryn monorepo and rebrands it, proven end-to-end on DeckCraft → **Oryn Deck**.

**Architecture:** A Rust rebrand tool (`oryn-rebrand`) driven by a per-app TOML manifest. Pure core (content rewrite + path plan, no I/O) wrapped by an applier. A residual-mark scanner is the gate: zero forbidden tokens may survive. Upstream is imported as a squashed subtree with an `upstream` remote retained; `crates/*` paths are preserved so `git log -p upstream/main -- crates/model` keeps working, while crate *names* and all product-facing identity change.

**Tech Stack:** Rust 2024 edition, rust-version 1.95, cargo workspace, egui/wgpu (inherited), Trunk for wasm, GitHub Actions, `cargo xtask` (inherited pattern).

**Spec:** `docs/superpowers/specs/2026-12-09-oryn-suite-design.md`

## Global Constraints

- Repo root: `D:\Coding\orynapps`. GitHub org `oryn-apps`. Monorepo.
- Copyright holder: **Multi-Class Holdings LLC**.
- Outbound license: apps/libs `GPL-3.0-or-later`; Hub `AGPL-3.0-or-later`. Per-file SPDX headers.
- Inherited files KEEP `LICENSE-MIT`, `LICENSE-APACHE`, `NOTICE`, `ATTRIBUTION.md` and every third-party notice. Apache-2.0 §4(b): changes must be stated.
- **`docs/brand/` is deleted on import** — trademarked ArtCraft logos, `LICENSE-brand.txt`.
- No ArtCraft name, wordmark, logo or mascot in any artifact.
- Product-facing identity rebrands; `crates/<name>` directory paths do NOT change.
- App id scheme `com.orynapps.<app>`. Display `Oryn Deck`. Binary `oryn-deck`. Extension `.oryndeck`.
- Repo stays **private** until the first app passes the residual-mark gate, then public.
- Delivery: standalone install · launcher · web — all first-class. **Hub never required.**
- Release targets Windows/Linux/macOS/Web all blocking; FreeBSD best-effort. Unsigned is acceptable.
- Upstream pin: `craft-libs` rev `82ae5969349f2f70175011e01983eea32e4ae905`, `craft-i18n` rev `bfed1eb8df6f6fa9afe6e1c6b4683e110fd9560d`.
- No telemetry. AI features BYO-key/local-models only.

## Review Focus

1. **Binary files corrupted by the rewriter** — icons, fonts, `.bin` weights, compressed corpora contain the byte sequence `deckcraft`; a naive rewrite silently destroys them. Expected: non-text files are never content-rewritten, only renamed.
2. **Inherited copyright and attribution lines rewritten** — rewriting `Copyright (c) 2026 ArtCraft Team` or `ATTRIBUTION.md` provenance is a license violation, not a rebrand. Expected: upstream copyright, `NOTICE` third-party blocks and `LICENSE-*` bodies are immutable.
3. **Upstream URLs rewritten** — `https://github.com/storytold/deckcraft` must survive verbatim in `NOTICE`, attribution and the `craft-libs`/`craft-i18n` git pins; rewriting them breaks the build and erases required provenance. Expected: a protected-literal list wins over token rules.
4. **Build-cfg tokens broken** — `deckcraft_nightly_v1` cfg flags and `DECKCRAFT_*` env vars are load-bearing; renaming one side only yields a silently mis-flavored or non-compiling build. Expected: cfg/env tokens rename as a matched set, asserted by a test.
5. **Web target silently dropped from CI** — the wasm build is the only check that the browser delivery mode still works; if `xtask wasm` is absent from CI, web rot goes unnoticed for months. Expected: wasm check is a required CI job.

---

## File Structure

| Path | Responsibility |
|---|---|
| `Cargo.toml` | workspace root; members `crates/*`, `apps/*`, `tools/*`, `xtask` |
| `tools/oryn-rebrand/src/rules.rs` | manifest types + token rule set; protected literals |
| `tools/oryn-rebrand/src/content.rs` | pure content rewrite (no I/O) |
| `tools/oryn-rebrand/src/plan.rs` | pure tree → RebrandPlan (renames, edits, deletions) |
| `tools/oryn-rebrand/src/apply.rs` | executes a RebrandPlan against a real tree |
| `tools/oryn-rebrand/src/scan.rs` | residual-mark scanner (the gate) |
| `tools/oryn-rebrand/src/bin/oryn-rebrand.rs` | CLI: `plan`, `apply`, `scan` |
| `manifests/oryn-deck.toml` | DeckCraft → Oryn Deck mapping |
| `xtask/src/licenses.rs` | license/SPDX presence check |
| `LICENSE-GPL`, `LICENSE-AGPL`, `NOTICE.oryn` | outbound license layer |
| `apps/oryn-deck`, `apps/oryn-deck-cli`, `apps/oryn-deck-web` | imported app crates (paths renamed: product-named) |
| `crates/*` | imported subsystem crates (paths **unchanged**) |
| `.github/workflows/ci.yml` | fmt, clippy, test, wasm, licenses, residual-scan |

---

## Task 1: Repo skeleton and license layer

**Files:**
- Create: `Cargo.toml`, `rust-toolchain.toml`, `.gitignore`, `LICENSE-GPL`, `LICENSE-AGPL`, `NOTICE.oryn`
- Create: `xtask/Cargo.toml`, `xtask/src/main.rs`, `xtask/src/licenses.rs`
- Test: `xtask/src/licenses.rs` (inline `#[cfg(test)] mod tests`)

**Interfaces:**
- Consumes: nothing.
- Produces: `fn check_licenses(root: &Path) -> Result<(), Vec<String>>` — `Err` lists missing required files. Invoked as `cargo xtask licenses`.

- [ ] **Step 1: Write the failing test**

```rust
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
    for f in ["LICENSE-GPL", "LICENSE-AGPL", "NOTICE.oryn"] {
        std::fs::write(dir.path().join(f), "x").unwrap();
    }
    assert!(check_licenses(dir.path()).is_ok());
}
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cargo test -p xtask licenses`
Expected: FAIL — `check_licenses` not found.

- [ ] **Step 3: Implement `check_licenses(root: &Path) -> Result<(), Vec<String>>` in `xtask/src/licenses.rs`**

Required set is the three files above. Wire `licenses` into the `xtask` subcommand dispatch in `xtask/src/main.rs`.

- [ ] **Step 4: Write the real license files**

`LICENSE-GPL` = verbatim GPL-3.0 text. `LICENSE-AGPL` = verbatim AGPL-3.0 text. `NOTICE.oryn` states: Oryn is a derivative work, copyright Multi-Class Holdings LLC, outbound GPL-3.0-or-later (Hub AGPL-3.0-or-later), upstream is `storytold/*` under MIT OR Apache-2.0 with those licenses retained, and that changes have been made (Apache-2.0 §4(b)).

- [ ] **Step 5: Run tests to verify they pass**

Run: `cargo test -p xtask licenses`
Expected: PASS

- [ ] **Step 6: Commit**

```bash
git add Cargo.toml rust-toolchain.toml .gitignore LICENSE-GPL LICENSE-AGPL NOTICE.oryn xtask
git commit -m "feat: repo skeleton, outbound license layer, xtask licenses check"
```

---

## Task 2: Rebrand content rewriter (pure)

**Files:**
- Create: `tools/oryn-rebrand/Cargo.toml`, `tools/oryn-rebrand/src/lib.rs`, `tools/oryn-rebrand/src/rules.rs`, `tools/oryn-rebrand/src/content.rs`
- Test: `tools/oryn-rebrand/src/content.rs` (inline tests)

**Interfaces:**
- Consumes: nothing.
- Produces:
  - `struct Rules { tokens: Vec<(String, String)>, protected: Vec<String>, cfg_pairs: Vec<(String, String)> }`
  - `fn rewrite(content: &str, rules: &Rules) -> String`
  - `fn is_text(bytes: &[u8]) -> bool`

- [ ] **Step 1: Write the failing tests**

```rust
fn deck_rules() -> Rules {
    Rules {
        tokens: vec![
            ("DeckCraft".into(), "Oryn Deck".into()),
            ("DECKCRAFT".into(), "ORYN_DECK".into()),
            ("deckcraft".into(), "oryn-deck".into()),
            ("ai.storyteller.deckcraft".into(), "com.orynapps.oryn-deck".into()),
        ],
        protected: vec!["https://github.com/storytold/deckcraft".into()],
        cfg_pairs: vec![("deckcraft_nightly_v1".into(), "oryn_deck_nightly_v1".into())],
    }
}

#[test]
fn display_name_is_rewritten() {
    assert_eq!(rewrite("pub const APP_NAME: &str = \"DeckCraft\";", &deck_rules()),
               "pub const APP_NAME: &str = \"Oryn Deck\";");
}

#[test]
fn app_id_wins_over_shorter_token() {
    assert_eq!(rewrite("ai.storyteller.deckcraft.desktop", &deck_rules()),
               "com.orynapps.oryn-deck.desktop");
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
fn binary_content_is_not_text() {
    assert!(!is_text(&[0x89, 0x50, 0x4E, 0x47, 0x00, 0x00]));
    assert!(is_text(b"plain deckcraft text"));
}
```

- [ ] **Step 2: Run tests to verify they fail**

Run: `cargo test -p oryn-rebrand content`
Expected: FAIL — `rewrite` not found.

- [ ] **Step 3: Implement `rewrite` and `is_text` in `tools/oryn-rebrand/src/content.rs`**

Apply in this order, which the tests pin: protect `protected` literals first (replace with opaque placeholders), then `cfg_pairs`, then `tokens` sorted by descending length so the longest match wins, then restore placeholders. `is_text` returns false on a NUL byte in the first 8 KiB or on invalid UTF-8.

- [ ] **Step 4: Run tests to verify they pass**

Run: `cargo test -p oryn-rebrand content`
Expected: PASS

- [ ] **Step 5: Commit**

```bash
git add tools/oryn-rebrand
git commit -m "feat(rebrand): pure content rewriter with protected literals and cfg pairs"
```

---

## Task 3: Immutable-file policy

**Files:**
- Modify: `tools/oryn-rebrand/src/rules.rs`
- Test: `tools/oryn-rebrand/src/rules.rs` (inline tests)

**Interfaces:**
- Consumes: `Rules` from Task 2.
- Produces: `fn is_immutable(rel_path: &Path) -> bool` — true for files whose content must never be rewritten.

- [ ] **Step 1: Write the failing tests**

```rust
#[test]
fn license_and_attribution_files_are_immutable() {
    for p in ["LICENSE-MIT", "LICENSE-APACHE", "NOTICE", "ATTRIBUTION.md",
              "licenses/some-dep.txt", "assets/fonts/OFL-Inter.txt"] {
        assert!(is_immutable(Path::new(p)), "{p} must be immutable");
    }
}

#[test]
fn source_files_are_mutable() {
    for p in ["crates/model/src/lib.rs", "apps/deckcraft/Cargo.toml", "README.md"] {
        assert!(!is_immutable(Path::new(p)), "{p} must be mutable");
    }
}
```

- [ ] **Step 2: Run tests to verify they fail**

Run: `cargo test -p oryn-rebrand rules`
Expected: FAIL — `is_immutable` not found.

- [ ] **Step 3: Implement `is_immutable(rel_path: &Path) -> bool` in `tools/oryn-rebrand/src/rules.rs`**

Immutable: any file whose name starts with `LICENSE`, `COPYING`, `NOTICE`, `ATTRIBUTION`, or that sits under `licenses/`, or whose name matches `OFL-*`/`LICENSE-*` anywhere in the tree.

- [ ] **Step 4: Run tests to verify they pass**

Run: `cargo test -p oryn-rebrand rules`
Expected: PASS

- [ ] **Step 5: Commit**

```bash
git add tools/oryn-rebrand/src/rules.rs
git commit -m "feat(rebrand): protect inherited license and attribution files from rewrite"
```

---

## Task 4: Rebrand plan builder (pure)

**Files:**
- Create: `tools/oryn-rebrand/src/plan.rs`
- Test: `tools/oryn-rebrand/src/plan.rs` (inline tests)

**Interfaces:**
- Consumes: `Rules`, `is_immutable`, `rewrite`, `is_text`.
- Produces:
  - `struct RebrandPlan { renames: Vec<(PathBuf, PathBuf)>, edits: Vec<PathBuf>, deletions: Vec<PathBuf> }`
  - `fn build_plan(entries: &[(PathBuf, Vec<u8>)], rules: &Rules, delete_globs: &[String]) -> RebrandPlan`

- [ ] **Step 1: Write the failing tests**

```rust
#[test]
fn product_named_app_dir_is_renamed_but_subsystem_paths_are_not() {
    let entries = vec![
        (PathBuf::from("apps/deckcraft/src/main.rs"), b"x".to_vec()),
        (PathBuf::from("crates/model/src/lib.rs"), b"x".to_vec()),
    ];
    let plan = build_plan(&entries, &deck_rules(), &[]);
    assert!(plan.renames.iter().any(|(f, t)|
        f == Path::new("apps/deckcraft/src/main.rs") && t == Path::new("apps/oryn-deck/src/main.rs")));
    assert!(!plan.renames.iter().any(|(f, _)| f == Path::new("crates/model/src/lib.rs")));
}

#[test]
fn brand_assets_are_deleted_not_rebranded() {
    let entries = vec![(PathBuf::from("docs/brand/artcraft-logo.svg"), b"<svg/>".to_vec())];
    let plan = build_plan(&entries, &deck_rules(), &["docs/brand/**".into()]);
    assert_eq!(plan.deletions, vec![PathBuf::from("docs/brand/artcraft-logo.svg")]);
    assert!(plan.edits.is_empty());
}

#[test]
fn binary_file_is_renamed_but_never_edited() {
    let png = vec![0x89, 0x50, 0x4E, 0x47, 0x00];
    let entries = vec![(PathBuf::from("assets/app-icon/deckcraft-mark.png"), png)];
    let plan = build_plan(&entries, &deck_rules(), &[]);
    assert!(plan.renames.iter().any(|(_, t)| t == Path::new("assets/app-icon/oryn-deck-mark.png")));
    assert!(plan.edits.is_empty());
}

#[test]
fn immutable_file_is_neither_edited_nor_renamed() {
    let entries = vec![(PathBuf::from("ATTRIBUTION.md"), b"deckcraft refs".to_vec())];
    let plan = build_plan(&entries, &deck_rules(), &[]);
    assert!(plan.edits.is_empty());
    assert!(plan.renames.is_empty());
}
```

- [ ] **Step 2: Run tests to verify they fail**

Run: `cargo test -p oryn-rebrand plan`
Expected: FAIL — `build_plan` not found.

- [ ] **Step 3: Implement `build_plan` in `tools/oryn-rebrand/src/plan.rs`**

Per entry, in order: match `delete_globs` → deletion and stop; `is_immutable` → skip entirely; path contains a token → rename (apply `rewrite` to the path string); `is_text` and content changes under `rewrite` → edit.

- [ ] **Step 4: Run tests to verify they pass**

Run: `cargo test -p oryn-rebrand plan`
Expected: PASS

- [ ] **Step 5: Commit**

```bash
git add tools/oryn-rebrand/src/plan.rs
git commit -m "feat(rebrand): plan builder — renames, edits, deletions"
```

---

## Task 5: Residual-mark scanner (the gate)

**Files:**
- Create: `tools/oryn-rebrand/src/scan.rs`
- Test: `tools/oryn-rebrand/src/scan.rs` (inline tests)

**Interfaces:**
- Consumes: `is_immutable`, `is_text`.
- Produces: `fn scan_residual(entries: &[(PathBuf, Vec<u8>)], forbidden: &[String]) -> Vec<Finding>` where `struct Finding { path: PathBuf, token: String, line: usize }`.

- [ ] **Step 1: Write the failing tests**

```rust
const FORBIDDEN: [&str; 4] = ["ArtCraft", "artcraft", "ai.storyteller", "DeckCraft"];

fn forbidden() -> Vec<String> { FORBIDDEN.iter().map(|s| s.to_string()).collect() }

#[test]
fn surviving_mark_in_source_is_a_finding() {
    let entries = vec![(PathBuf::from("crates/ui-egui/src/flavor.rs"),
                        b"// made with DeckCraft\n".to_vec())];
    let f = scan_residual(&entries, &forbidden());
    assert_eq!(f.len(), 1);
    assert_eq!(f[0].token, "DeckCraft");
    assert_eq!(f[0].line, 1);
}

#[test]
fn marks_inside_immutable_attribution_are_not_findings() {
    let entries = vec![(PathBuf::from("NOTICE"),
                        b"Copyright (c) 2026 ArtCraft Team\n".to_vec())];
    assert!(scan_residual(&entries, &forbidden()).is_empty());
}

#[test]
fn binary_files_are_not_scanned_for_text_marks() {
    let entries = vec![(PathBuf::from("assets/icon.png"),
                        [&[0x89u8, 0x50][..], b"artcraft"].concat())];
    assert!(scan_residual(&entries, &forbidden()).is_empty());
}

#[test]
fn clean_tree_yields_no_findings() {
    let entries = vec![(PathBuf::from("src/lib.rs"), b"Oryn Deck\n".to_vec())];
    assert!(scan_residual(&entries, &forbidden()).is_empty());
}
```

- [ ] **Step 2: Run tests to verify they fail**

Run: `cargo test -p oryn-rebrand scan`
Expected: FAIL — `scan_residual` not found.

- [ ] **Step 3: Implement `scan_residual` in `tools/oryn-rebrand/src/scan.rs`**

Skip immutable and non-text entries. Report one `Finding` per token occurrence with a 1-based line number.

- [ ] **Step 4: Run tests to verify they pass**

Run: `cargo test -p oryn-rebrand scan`
Expected: PASS

- [ ] **Step 5: Commit**

```bash
git add tools/oryn-rebrand/src/scan.rs
git commit -m "feat(rebrand): residual-mark scanner"
```

---

## Task 6: Applier and CLI

**Files:**
- Create: `tools/oryn-rebrand/src/apply.rs`, `tools/oryn-rebrand/src/bin/oryn-rebrand.rs`
- Create: `manifests/oryn-deck.toml`
- Test: `tools/oryn-rebrand/tests/apply_tree.rs`

**Interfaces:**
- Consumes: `build_plan`, `scan_residual`, `Rules`.
- Produces:
  - `fn read_tree(root: &Path) -> io::Result<Vec<(PathBuf, Vec<u8>)>>`
  - `fn apply_plan(root: &Path, plan: &RebrandPlan, rules: &Rules) -> io::Result<()>`
  - `fn load_manifest(path: &Path) -> Result<Rules, ManifestError>` plus `delete_globs`
  - CLI: `oryn-rebrand plan|apply|scan --manifest <m> --root <dir>`

- [ ] **Step 1: Write the failing integration test**

```rust
#[test]
fn apply_then_scan_leaves_no_residual_marks() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    std::fs::create_dir_all(root.join("apps/deckcraft/src")).unwrap();
    std::fs::create_dir_all(root.join("docs/brand")).unwrap();
    std::fs::write(root.join("apps/deckcraft/src/main.rs"),
                   "const N: &str = \"DeckCraft\";").unwrap();
    std::fs::write(root.join("docs/brand/artcraft-logo.svg"), "<svg/>").unwrap();
    std::fs::write(root.join("NOTICE"), "Copyright (c) 2026 ArtCraft Team").unwrap();

    let (rules, globs) = load_manifest(Path::new("../../manifests/oryn-deck.toml")).unwrap();
    let plan = build_plan(&read_tree(root).unwrap(), &rules, &globs);
    apply_plan(root, &plan, &rules).unwrap();

    assert!(root.join("apps/oryn-deck/src/main.rs").exists());
    assert!(!root.join("apps/deckcraft").exists());
    assert!(!root.join("docs/brand").exists());
    assert!(root.join("NOTICE").exists());
    assert!(scan_residual(&read_tree(root).unwrap(), &rules.forbidden).is_empty());
}
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cargo test -p oryn-rebrand --test apply_tree`
Expected: FAIL — `apply_plan` not found.

- [ ] **Step 3: Write `manifests/oryn-deck.toml`**

Holds `tokens`, `protected`, `cfg_pairs`, `forbidden`, `delete_globs` with the exact values from Global Constraints: display `Oryn Deck`, binary/slug `oryn-deck`, id `com.orynapps.oryn-deck`, extension `.oryndeck`, `delete_globs = ["docs/brand/**"]`, protected upstream URLs and the two git revs.

- [ ] **Step 4: Implement `read_tree`, `apply_plan`, `load_manifest` and the CLI**

`read_tree` skips `.git`. `apply_plan` applies deletions, then content edits, then renames (deepest path first so parent dirs empty cleanly), then removes emptied directories.

- [ ] **Step 5: Run test to verify it passes**

Run: `cargo test -p oryn-rebrand --test apply_tree`
Expected: PASS

- [ ] **Step 6: Commit**

```bash
git add tools/oryn-rebrand manifests/oryn-deck.toml
git commit -m "feat(rebrand): tree applier, manifest loader and CLI"
```

---

## Task 7: Import DeckCraft and craft-libs as squashed subtrees

**Files:**
- Modify: `Cargo.toml` (workspace members, `[workspace.dependencies]` git pins)
- Create: `docs/upstream.md`
- Test: `tests/import_integrity.rs`

**Interfaces:**
- Consumes: nothing from earlier tasks.
- Produces: `apps/deckcraft*` and `crates/*` present at upstream paths; remote `upstream-deckcraft` configured.

- [ ] **Step 1: Write the failing test**

```rust
#[test]
fn upstream_remote_is_retained_and_paths_imported() {
    let remotes = std::process::Command::new("git").args(["remote"]).output().unwrap();
    let remotes = String::from_utf8(remotes.stdout).unwrap();
    assert!(remotes.contains("upstream-deckcraft"));
    for p in ["crates/model", "crates/render", "apps/deckcraft", "apps/deckcraft-web"] {
        assert!(Path::new(p).exists(), "{p} missing from import");
    }
}
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cargo test --test import_integrity`
Expected: FAIL — remote absent, paths missing.

- [ ] **Step 3: Import upstream, squashed, with the remote retained**

```bash
git remote add upstream-deckcraft https://github.com/storytold/deckcraft.git
git fetch --depth 1 upstream-deckcraft main
git read-tree --prefix= -u FETCH_HEAD   # single squashed import commit, upstream paths preserved
```

Fork `storytold/craft-libs` to `oryn-apps/craft-libs` with `gh repo fork --org oryn-apps --fork-name craft-libs` and repoint the `[workspace.dependencies]` git URLs at it, keeping rev `82ae5969349f2f70175011e01983eea32e4ae905`. Record in `docs/upstream.md`: the remotes, the pinned revs, and that `crates/*` paths are preserved so `git log -p upstream-deckcraft/main -- crates/<name>` works.

- [ ] **Step 4: Run test to verify it passes**

Run: `cargo test --test import_integrity`
Expected: PASS

- [ ] **Step 5: Verify the unmodified import builds**

Run: `cargo build --workspace`
Expected: success, before any rebranding.

- [ ] **Step 6: Commit**

```bash
git add -A
git commit -m "chore: import storytold/deckcraft (squashed) and pin forked craft-libs"
```

---

## Task 8: Rebrand DeckCraft to Oryn Deck

**Files:**
- Modify: everything the plan touches under `apps/`, `crates/`, `packaging/`, `assets/`, `omastore.toml`
- Delete: `docs/brand/**`
- Create: `assets/app-icon/oryn-deck-mark.svg` and the `hicolor` PNG set
- Test: `tests/rebrand_gate.rs`

**Interfaces:**
- Consumes: `oryn-rebrand` CLI, `manifests/oryn-deck.toml`.
- Produces: binary `oryn-deck`, display `Oryn Deck`, id `com.orynapps.oryn-deck`, extension `.oryndeck`.

- [ ] **Step 1: Write the failing test**

```rust
#[test]
fn no_forbidden_marks_survive_in_the_repo() {
    let (rules, _) = load_manifest(Path::new("manifests/oryn-deck.toml")).unwrap();
    let findings = scan_residual(&read_tree(Path::new(".")).unwrap(), &rules.forbidden);
    assert!(findings.is_empty(), "residual marks: {findings:#?}");
}

#[test]
fn brand_assets_are_gone() {
    assert!(!Path::new("docs/brand").exists());
}

#[test]
fn app_identity_is_oryn() {
    let main = std::fs::read_to_string("apps/oryn-deck/src/main.rs").unwrap();
    assert!(main.contains(".oryndeck"));
    assert!(std::fs::read_to_string("omastore.toml").unwrap().contains("oryn-deck"));
}
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cargo test --test rebrand_gate`
Expected: FAIL — marks present, `docs/brand` exists.

- [ ] **Step 3: Apply the rebrand**

Run: `cargo run -p oryn-rebrand -- apply --manifest manifests/oryn-deck.toml --root .`

- [ ] **Step 4: Replace the deleted icon set**

Author `assets/app-icon/oryn-deck-mark.svg`, generate the `hicolor` PNG sizes and the Windows `.ico` with the inherited `cargo xtask ico`. Placeholder artwork is acceptable here; it must simply contain no ArtCraft mark.

- [ ] **Step 5: Run tests and the inherited gates**

Run: `cargo test --test rebrand_gate && cargo xtask ci`
Expected: PASS — including the inherited `assets`, `layers` and `wasm` checks.

- [ ] **Step 6: Commit**

```bash
git add -A
git commit -m "feat: rebrand DeckCraft to Oryn Deck; drop trademarked brand assets"
```

---

## Task 9: Prove the three delivery modes

**Files:**
- Create: `tests/delivery_modes.rs`, `docs/delivery-modes.md`
- Modify: `apps/oryn-deck-web/Trunk.toml`

**Interfaces:**
- Consumes: the rebranded workspace.
- Produces: evidence that standalone, launcher-less and web modes all work.

- [ ] **Step 1: Write the failing test**

```rust
#[test]
fn cli_runs_with_no_launcher_and_no_hub_env() {
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_oryn-deck-cli"))
        .arg("info")
        .env_remove("ORYN_LAUNCHER")
        .env_remove("ORYN_HUB_URL")
        .output()
        .unwrap();
    assert!(out.status.success(), "stderr: {}", String::from_utf8_lossy(&out.stderr));
    assert!(String::from_utf8_lossy(&out.stdout).contains("Oryn Deck"));
}
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cargo test --test delivery_modes`
Expected: FAIL until the CLI binary name and display string are correct.

- [ ] **Step 3: Make the test pass, then verify the web mode by hand**

Run: `cargo xtask wasm`, then `trunk build --release` from `apps/oryn-deck-web`. Confirm `dist/web` is produced and loads from a static file server with no Hub running. Record both results and the native standalone launch in `docs/delivery-modes.md`.

- [ ] **Step 4: Run tests to verify they pass**

Run: `cargo test --test delivery_modes`
Expected: PASS

- [ ] **Step 5: Commit**

```bash
git add tests/delivery_modes.rs docs/delivery-modes.md apps/oryn-deck-web/Trunk.toml
git commit -m "test: prove standalone, launcher-less and web delivery modes"
```

---

## Task 10: CI pipeline

**Files:**
- Create: `.github/workflows/ci.yml`
- Delete: inherited workflows that reference upstream infrastructure — `nightly-*.yml`, `notify-services.yml`, `sonarcloud.yml`, `freebsd.yml`
- Test: `.github/workflows/ci.yml` asserted by `tests/ci_contract.rs`

**Interfaces:**
- Consumes: `cargo xtask ci`, `cargo xtask licenses`, `cargo test --test rebrand_gate`.
- Produces: a required-checks contract.

- [ ] **Step 1: Write the failing test**

```rust
#[test]
fn ci_runs_every_required_gate_on_every_release_platform() {
    let ci = std::fs::read_to_string(".github/workflows/ci.yml").unwrap();
    for gate in ["xtask licenses", "xtask ci", "rebrand_gate", "xtask wasm"] {
        assert!(ci.contains(gate), "CI is missing gate: {gate}");
    }
    for runner in ["ubuntu-latest", "windows-latest", "macos-latest"] {
        assert!(ci.contains(runner), "CI is missing runner: {runner}");
    }
}
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cargo test --test ci_contract`
Expected: FAIL — workflow absent.

- [ ] **Step 3: Write `.github/workflows/ci.yml`**

Matrix over `ubuntu-latest`, `windows-latest`, `macos-latest`; steps run `cargo xtask licenses`, `cargo xtask ci`, `cargo test --workspace`, `cargo test --test rebrand_gate`. The wasm check runs once on Linux. Delete the inherited workflows listed above; they target upstream's self-hosted runners, Sonar project and notification services.

- [ ] **Step 4: Run test to verify it passes**

Run: `cargo test --test ci_contract`
Expected: PASS

- [ ] **Step 5: Commit and push**

```bash
git add .github/workflows
git commit -m "ci: gates on Linux, Windows, macOS plus wasm; drop upstream-only workflows"
git push -u origin main
```

---

## Task 11: Adopt the inherited parity harness

**Files:**
- Modify: `xtask/src/parity.rs` (inherited), `docs/parity-checklist.md` (inherited)
- Create: `docs/parity-gates.md`
- Test: `xtask/src/parity.rs` (inline test)

**Interfaces:**
- Consumes: the inherited `cargo xtask parity` command.
- Produces: `fn parity_summary(checklist: &str) -> ParitySummary { supported: usize, total: usize, percent: f32 }`

- [ ] **Step 1: Write the failing test**

```rust
#[test]
fn summary_counts_supported_features() {
    let md = "- [x] bullets\n- [x] tables\n- [ ] smartart\n";
    let s = parity_summary(md);
    assert_eq!((s.supported, s.total), (2, 3));
    assert!((s.percent - 66.6).abs() < 0.5);
}
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cargo test -p xtask parity`
Expected: FAIL if the inherited helper has no such function or a different shape.

- [ ] **Step 3: Implement or adapt `parity_summary` and record the gates**

Keep the inherited checklist content — it is a real PowerPoint feature inventory and re-deriving it is waste. Write `docs/parity-gates.md` stating both gates from the spec: the tracked matrix percentage in CI, and the release gate that the owner works in Oryn Deck for a month without opening PowerPoint.

- [ ] **Step 4: Run test to verify it passes**

Run: `cargo test -p xtask parity`
Expected: PASS

- [ ] **Step 5: Commit**

```bash
git add xtask/src/parity.rs docs/parity-checklist.md docs/parity-gates.md
git commit -m "feat: adopt inherited parity harness and record the two parity gates"
```

---

## Task 12: Make the repo public

**Files:**
- Create: `README.md`, `CONTRIBUTING.md`, `SECURITY.md`
- Modify: none

**Interfaces:**
- Consumes: a green CI and an empty residual-mark scan.
- Produces: a public repository at `github.com/oryn-apps/oryn`.

- [ ] **Step 1: Verify the gates that authorize going public**

Run: `cargo test --test rebrand_gate && cargo xtask licenses && cargo xtask ci`
Expected: all PASS. The spec forbids publishing before the first app is de-branded and license-compliant.

- [ ] **Step 2: Write `README.md`, `CONTRIBUTING.md`, `SECURITY.md`**

`README.md` states what Oryn is, that it is a derivative of `storytold/*` under MIT OR Apache-2.0 with changes made, the outbound GPL/AGPL split, copyright Multi-Class Holdings LLC, and the three delivery modes. No ArtCraft marks, no claim of affiliation.

- [ ] **Step 3: Flip visibility and confirm CI is unmetered**

```bash
gh repo edit oryn-apps/oryn --visibility public --accept-visibility-change-consequences
```

Confirm the next Actions run bills zero minutes.

- [ ] **Step 4: Commit**

```bash
git add README.md CONTRIBUTING.md SECURITY.md
git commit -m "docs: README, contributing and security policy for public release"
```

---

## Self-Review

**1. Spec coverage.** Monorepo + carve-outs → Task 1, 7. Hard fork with retained upstream remote → Task 7. No internal path renames → Task 4 (test pins `crates/model` unchanged). Trademark removal → Tasks 4, 5, 8. Inherited attribution preserved → Task 3. GPL/AGPL outbound → Task 1. Three delivery modes, Hub never required → Task 9. All four platforms, unsigned acceptable → Task 10. Parity matrix → Task 11. Private-until-compliant → Task 12. Fixtures generated not stored → no corpora imported in this plan, so not yet exercised; it binds the next plan. **Not covered, by design:** Hub, Base, Mail, Solid, the remaining 21 forks, web file access, storage connectors — each needs its own plan.

**2. Step scan.** Every step names a command, a signature, or an exact file. The one judgement left open is the placeholder icon artwork in Task 8 Step 4, which is deliberate — it only has to contain no ArtCraft mark.

**3. Type consistency.** `Rules` is defined in Task 2 and gains `forbidden` in Task 5's manifest usage — Task 6 Step 3 is where `forbidden` and `delete_globs` enter the manifest, and Tasks 8 and 11 read them back through `load_manifest`. `RebrandPlan` fields are used identically in Tasks 4, 6 and 8. `scan_residual`/`read_tree`/`build_plan`/`apply_plan` signatures match across Tasks 4, 5, 6, 8.

**4. Review Focus coverage.** Binary corruption → Task 4 `binary_file_is_renamed_but_never_edited`, Task 5 `binary_files_are_not_scanned_for_text_marks`. Attribution rewritten → Task 3 both tests, Task 4 `immutable_file_is_neither_edited_nor_renamed`, Task 5 `marks_inside_immutable_attribution_are_not_findings`. Upstream URLs → Task 2 `protected_upstream_url_survives_verbatim`. Build-cfg tokens → Task 2 `cfg_token_renames_as_matched_set`. Web dropped from CI → Task 10 `ci_runs_every_required_gate_on_every_release_platform`.

**5. Proportion.** Twelve tasks for a pipeline that must run 22 more times. The code blocks are tests and exact signatures; no function bodies are transcribed.
