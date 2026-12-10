# Oryn progress log

Oryn's own history, newest first. It starts at the fork.

The development log of the application this was forked from is kept verbatim
in [`docs/upstream-roadmap.md`](docs/upstream-roadmap.md), under its original
product names. That work belongs to the ArtCraft Team and its contributors,
not to this project.

| Date | What changed |
|---|---|
| 2026-12-10 | What the application writes was checked against the formats themselves, not against its own tests: a saved document's first member is a stored `mimetype` carrying Oryn Deck's own media type, its PowerPoint export is a 56-part package with eight slides, and its PDF export is a PDF 1.7 file with eight pages. The headless renderer drew all eight slides at 960×540. |
| 2026-12-10 | The desktop application was run and photographed through its own control channel: it opens the sample deck, serves authenticated automation, and none of its 388 commands carries a name from the application it was forked from. The browser build was run the same day. Both delivery modes have now been seen working, rather than inferred from a successful compile. |
| 2026-12-10 | Agents had no folder to work in. The helper the fork inherited refuses an application name that is not one plain path component, and "Oryn Deck" has a space, so it returned nothing and an agent whose folders the person had not set by hand was refused outright — while the source said it would get `Documents/Oryn/Agents/Oryn Deck`. The folder is now the application's own, defined once for both the window and the MCP server. |
| 2026-12-10 | The browser build was run for the first time rather than type-checked: it starts, renders the sample deck and reports no errors. The published wasm carries the build machine's paths into the console, which is recorded for the release pipeline to remap. |
| 2026-12-10 | The site job had been failing on every push, on the parity figure the project actually measured: it guarded the ledger by grepping for any high percentage. The figure is now checked against the one `cargo xtask parity` computes, and no application may publish a number with no checklist behind it. |
| 2026-12-10 | Three release pipelines were broken by the import and nothing noticed: the rebrand put a product name with a space in it inside a Python keyword argument, a shell `for` list and a .NET type name, so the macOS nightly and Windows packaging scripts did not parse. Fixed, and `cargo xtask ci` now parses every shell, Python and PowerShell file. |
| 2026-12-10 | Oryn Deck owns its file format. The container crate is forked from craft-libs, so what the application saves carries its own media type instead of the one naming the product it was forked from; documents written by DeckCraft and SlideCraft still open. |
| 2026-12-10 | The interface speaks its languages again. The rename moved the catalog file this build looks for, so every translation in every language had been silently failing to load since the import; the catalogs now ship in the repository with the product names rewritten. |
| 2026-12-10 | `cargo xtask ci` green for the first time since the import: formatting, dependency layering, clippy, the whole test suite, doctests, asset attribution and the WebAssembly check, on Windows with craft-fonts supplied. |
| 2026-12-10 | Oryn Deck draws its own icon: the Oryn mark over a slide's edge, replacing the icon inherited from the application this was forked from, across the stable, nightly, Linux, macOS and Windows sets and the mark shown in About. `packaging/icns.py` lets the macOS icon be rebuilt without macOS. |
| 2026-12-10 | Four defects the rename introduced and one it exposed: autorecover saved files it could never find again, the file dialogs offered a type the application refused, neither the desktop nor the command line could write the application's own format, and three test fonts had been renamed in source but not in the font. |
| 2026-12-09 | Oryn Deck imported from upstream and rebranded. The workspace builds on Windows; `cargo fmt` and the brand and licence gates pass; the test suite is red on one pre-existing upstream failure, recorded in [`docs/known-issues.md`](docs/known-issues.md). Oryn Deck can still open documents written by the application it was forked from. The in-app updater was rebuilt to point at this project rather than upstream's release feed. |
| 2026-12-09 | `tools/oryn-rebrand`: the import pipeline, with its gates — no upstream trademark may survive in product source, and the outbound licence layer must be intact. |
| 2026-12-09 | orynapps.com: the site and the parity ledger, generated from the same data the repository uses. |
| 2026-12-09 | Project started. GPL-3.0-or-later for applications and libraries, AGPL-3.0-or-later for Hub. |
