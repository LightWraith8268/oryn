# Oryn progress log

Oryn's own history, newest first. It starts at the fork.

The development log of the application this was forked from is kept verbatim
in [`docs/upstream-roadmap.md`](docs/upstream-roadmap.md), under its original
product names. That work belongs to the ArtCraft Team and its contributors,
not to this project.

| Date | What changed |
|---|---|
| 2026-12-09 | Oryn Deck imported from upstream and rebranded. The workspace builds on Windows; `cargo fmt` and the brand and licence gates pass; the test suite is red on one pre-existing upstream failure, recorded in [`docs/known-issues.md`](docs/known-issues.md). Oryn Deck can still open documents written by the application it was forked from. The in-app updater was rebuilt to point at this project rather than upstream's release feed. |
| 2026-12-09 | `tools/oryn-rebrand`: the import pipeline, with its gates — no upstream trademark may survive in product source, and the outbound licence layer must be intact. |
| 2026-12-09 | orynapps.com: the site and the parity ledger, generated from the same data the repository uses. |
| 2026-12-09 | Project started. GPL-3.0-or-later for applications and libraries, AGPL-3.0-or-later for Hub. |
