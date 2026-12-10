# Upstream

Oryn is a hard fork. Upstream remotes are kept read-only, for mining features
and fixes, never for merging.

| Remote | URL | Imported at |
|---|---|---|
| `upstream-deckcraft` | https://github.com/storytold/deckcraft | `a198beff6d156595e8757d8276d3ef161e54f19a` |

Pinned upstream libraries (consumed, not forked into this tree):

| Crate source | Revision |
|---|---|
| `storytold/craft-libs` | `82ae5969349f2f70175011e01983eea32e4ae905` |

`craft-deckcraft-format` is no longer consumed either: it was forked into
`deck/crates/container` at the craft-libs revision above, because it decides the
media type stamped into every file the application saves.
docs/craft-libs-decision.md measures what is left and why this one went
first.

The translation catalogs are no longer consumed: they were copied into
`i18n/locales` at the revision below, with the application's catalog renamed
and the product names rewritten, because upstream spells its own product name
in the rows and names the catalog file after its own application. The revision
is kept so a later import can see what has changed since.

| Copied in | Revision |
|---|---|
| `storytold/craft-i18n` → `i18n/locales` | `bfed1eb8df6f6fa9afe6e1c6b4683e110fd9560d` |

## The upstream remote is fetched shallow by default

`git clone --depth 1` leaves `upstream-deckcraft` with a single commit, so
every command below returns the import date and looks like an answer rather
than a failure. Before mining history, deepen it once:

    git fetch --unshallow upstream-deckcraft

For deckcraft that is 16 MB and 3,126 commits, and takes `.git` from 6 MB to
22 MB. Dating a feature against upstream is how a parity row gets checked
rather than inherited; see `docs/known-issues.md`.

## Why `crates/<name>` paths never move

The rebrand renames crate *names* and all product-facing identity, but never
the `crates/<name>` directory paths. That is deliberate: it keeps

    git log -p upstream-deckcraft/main -- crates/model
    git log -p --follow -- deck/crates/model

useful for years, on both sides. Mining value decays as the code diverges
functionally, which is accepted; throwing it away on day one for no gain is
not.

Each application now sits under a directory of its own (`deck/`, and the next
one beside it) so that two applications can both have a `crates/engine`; see
`workspace-layout.md`. The part that matters is unchanged: below that
directory, every path is still the one the file had upstream, so the comparison
above is a prefix away rather than a rename away. Git follows the move, which
is why the second command carries `--follow`.

`apps/deckcraft*` are the exception — those paths carry an upstream product
name, so they move to `apps/oryn-deck*`.

## Licensing

Upstream is MIT OR Apache-2.0. Those licenses, the upstream `NOTICE` and
`ATTRIBUTION.md`, and every third-party notice are retained verbatim; the
rebrand tool treats them as immutable. The combined work is GPL-3.0-or-later
(AGPL-3.0-or-later for Hub). See `NOTICE.oryn`.

## Upstream repo licences — verified by file, not by API

`gh repo list --json licenseInfo` returns `NONE` for every storytold repo,
including `deckcraft`, which demonstrably ships both `LICENSE-MIT` and
`LICENSE-APACHE`. GitHub's detector cannot resolve a dual licence, so that
field is useless here. Licence status must be read from the repo's own files.

Checked 2026-12-09 via `gh api repos/storytold/<repo>/contents`:

| Repo | Licence files present | Status |
|---|---|---|
| `deckcraft` | LICENSE-MIT, LICENSE-APACHE, NOTICE | MIT OR Apache-2.0 — forked |
| `craft-libs` | LICENSE-MIT, LICENSE-APACHE, NOTICE, licenses/ | MIT OR Apache-2.0 — forkable |
| `craft-fonts` | LICENSE-MIT, LICENSE-APACHE | MIT OR Apache-2.0 — forkable |
| `craft-i18n` | LICENSE-MIT, LICENSE-APACHE | MIT OR Apache-2.0 — forkable |
| `craft-contrib` | none | all rights reserved — do not use |
| `craft-common-actions` | none | all rights reserved — do not use |

### The rest of the organisation, checked 2026-12-10

Every public repo whose name carries the suite, plus the support repos the
fork might reach for. Same method: read the files, never the API field.

| Repo | Licence files present | Status |
|---|---|---|
| `anicraft` `cadcraft` `craft-anything` `designcraft` `effectcraft` `figcraft` `filmcraft` `gridcraft` `lightcraft` `loopcraft` `materialcraft` `photocraft` `soundcraft` `stencilcraft` `texturecraft` `vectorcraft` `wordcraft` `artcraft` | LICENSE-MIT, LICENSE-APACHE, NOTICE | MIT OR Apache-2.0 — forkable |
| `pdfcraft` | the same, plus LICENSES.toml | MIT OR Apache-2.0 — forkable |
| `autocraft` | LICENSE-MIT, LICENSE-APACHE, LICENSE-brand.txt | MIT OR Apache-2.0 — forkable, see below |
| `craft-launcher` | LICENSE-MIT, LICENSE-APACHE, NOTICE | MIT OR Apache-2.0 — forkable |
| `craft-extensions` | LICENSE-MIT, LICENSE-APACHE | MIT OR Apache-2.0 — forkable |
| `craft-ai-integrations` | LICENSE-MIT, LICENSE-APACHE | MIT OR Apache-2.0 — forkable |
| `craft-font-index` | LICENSE (Apache-2.0 alone) | Apache-2.0 — usable, one-way into GPLv3 |
| `acadrust` | LICENSE (MPL-2.0) | MPL-2.0 — usable, see below |
| `tokencraft` | LICENSE (AGPL-3.0) | AGPL-3.0 — see below |
| `craft-skills` `crafthub` `craft-wiki` `artcraftx` `craft-pr-review-tool` | none | all rights reserved — do not use |

Three need more than a row:

- **`autocraft`** carries a third licence file. It says the two ArtCraft mark
  files under `web/public/` are trademarks, are not covered by the repository's
  licence, and that "forks and other deployments must remove or replace them".
  That is what the rebrand does to every brand asset anyway, so the carve-out
  costs nothing — but the manifest for that import must delete those two files
  explicitly rather than rely on a scan that only reads text.
- **`acadrust`** is MPL-2.0, not MIT OR Apache-2.0. MPL-2.0 §3.3 permits
  distributing a larger work under the GPL, so it can be used, but the MPL
  files keep their own terms and their source must stay available. Not a
  licence to fold silently into a GPL crate: keep it in a crate of its own.
- **`tokencraft`** is AGPL-3.0. That is compatible with our GPLv3 in the
  direction that matters — GPLv3 §13 permits the combination — but the AGPL
  part keeps its network-use obligation. It would be at home in Hub, which is
  AGPL already, and wrong inside a desktop application licensed GPL.

One method note, paid for the hard way: the first pass over these repos hid
`gh`'s errors with `2>/dev/null`, and a transient failure came back as "no
licence file" for `craft-extensions`, which in fact carries both. A silent
error reads exactly like an answer. Every "none" above was re-checked with
errors visible.

Consequences:

- The three library repos can be forked when we want to stop depending on
  storytold's git revs. Until then the pinned revs stay in `Cargo.toml` as
  protected literals, which is sound: MIT/Apache inputs to a GPL work are
  fine, and the pins are immutable.
- `craft-contrib` and `craft-common-actions` are off limits. Every workflow
  that calls `craft-common-actions` is deleted on import, which is why Oryn
  writes its own CI rather than adapting theirs.
- Font faces inside `craft-fonts` carry their own licences (OFL and similar)
  independent of the repo's MIT/Apache wrapper. Those travel with the files
  and must be preserved on any fork.

## Fonts are optional at build time

`deck/crates/fonts/build.rs` reads `CRAFT_FONTS_DIR` (pointed at `../craft-fonts`
by `.cargo/config.toml`). When the directory is absent it prints
`cargo::warning=building without craft-fonts` and builds with no embedded
faces. `CRAFT_FONTS_REQUIRED` turns that warning into an error.

So the workspace builds without the font checkout, and releases must set both
variables or they will ship an application with no embedded fonts.

## Forked third-party dependencies

Upstream maintains its own forks of three crates, pinned by rev in
`Cargo.toml`:

| Crate | Fork |
|---|---|
| `egui` | `https://github.com/storytold/egui.git` |
| `winit` | `https://github.com/storytold/winit.git` |
| `cpal` | `https://github.com/storytold/cpal` |

These are protected literals in the rebrand manifest. Rewriting the
organisation name in them produces URLs for repositories that do not exist,
and cargo fails with a 404 before compiling anything — which is exactly how
the first post-rebrand build failed.

They join `craft-libs`, `craft-fonts` and `craft-i18n` on the list of things
to fork when we want to stop depending on storytold. Until then the pinned
revs are immutable, so the dependency is stable rather than merely borrowed.

## What the rebrand deliberately changes beyond names

- `license` in crate metadata becomes `GPL-3.0-or-later`, and the About
  dialog and Windows `LegalCopyright` resource with it. The inherited licence
  files keep saying MIT OR Apache-2.0, which is correct: that is the licence
  the code arrived under.
- `repository` and the in-app GitHub and issue links point at
  `oryn-apps/oryn`. Shipping an application whose "report a bug" link opens
  another project's tracker would be a real defect, not a cosmetic one.
- The copyright holder of the combined work becomes Multi-Class Holdings LLC.
  Upstream's own notices are immutable and keep naming the ArtCraft Team.

## Changes made to the source beyond token substitution

The rebrand tool only substitutes tokens. These are hand changes made after
the import, and a fresh re-import would need them again. There is no patch
system yet; that is open work.

### The in-app updater (`deck/crates/ui-egui/src/lib.rs`)

Upstream's `UPDATE_APP` inherited `craft::update::suite::DECKCRAFT`. That
table entry is

```rust
App::new("deckcraft", "DeckCraft", "Presentations and slide shows", "storytold/deckcraft")
```

and the `repo` field is documented in craft-libs as *"Releases are only ever
downloaded from this repository."* Keeping it would have shipped an Oryn
application whose updater polls upstream's repository and offers to install
their build over ours. The identity is now constructed locally, pointing at
`oryn-apps/oryn`, with Oryn's accent colour, developer name, and an explicit
`bundle_id_override`, since the suite default is `ai.storyteller.<id>`.

Nothing about this looks like a trademark, so the brand gate could not have
caught it. It was found by reading a compile error.

### Translation word ids

The i18n macro requires a word id of the form `module.camelCase`, and a module
name cannot contain a hyphen, so `deckcraft.slideInserted` could not become
`oryn-deck.slideInserted`. Six ids now use the `oryndeck.` module. They are
enumerated in the manifest rather than handled by a `deckcraft.` prefix rule,
because the same prefix also appears in filenames (`deckcraft.exe`,
`deckcraft.tsv`) that must keep the hyphenated form, and in egui namespace ids
where either spelling is harmless.
