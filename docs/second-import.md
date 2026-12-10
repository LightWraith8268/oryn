# Importing the second application

Everything the next import needs, and the three things that must be settled
before it is run. Written while preparing `stencilcraft`, the application the
workspace move was made for.

## What is ready

`manifests/oryn-stencil.toml` is written and `oryn-rebrand plan` runs clean
against a shallow clone of `storytold/stencilcraft`:

    388 files: 118 renames, 225 edits, 18 deletions

The renames are the ones we want. Every `crates/<name>` directory keeps its
upstream path, `apps/stencilcraft` becomes `apps/oryn-stencil`, the Linux
packaging ids become `com.orynapps.oryn-stencil.*`, and the deletions are
upstream's workflows, its agent governance and `docs/brand/`, which holds two
ArtCraft logos and the brand licence that tells forks to remove them.

Licence, read from the repository's own files on 2026-12-10: LICENSE-MIT,
LICENSE-APACHE, NOTICE. MIT OR Apache-2.0, forkable. See `upstream.md`.

The manifest's own findings, which the Oryn Deck manifest has no equivalent of:

- **VectorCraft is a dependency, not a mention.** This application edits vector
  paths through VectorCraft's engine, so `vectorcraft-engine`, `-geom`,
  `-pathops` and `-text` are upstream's names for upstream's code. They are
  protected, with both spellings, or cargo looks for packages that do not
  exist. The sibling product's name therefore survives in this application by
  necessity, which is a trademark question the Oryn Deck import did not raise.
- **`stencilcraft_` appears 1,456 times** and goes in `cfg_pairs` for the
  ordering reason the Oryn Deck manifest explains at length: the document
  extension `.stencilcraft` is the same length, so longest-match-first cannot
  separate them.
- Two translation word ids (`stencilcraft.modern`, `stencilcraft.editor`) need
  the hyphen-free form, as Oryn Deck's did.

## The three things to settle first

One of them is now settled; it is kept here with its answer.

### 1. Packaging and assets have to become per-application

They are at the repository root today, which worked while there was one
application. The two trees collide by filename, not just in spirit:

    icons.sh   nightly-archive.py   nightly-common.sh   nightly-tests.py
    nightly-release-tests.py   nightly_paths.py   linux/   macos/   freebsd/

Same names, different content. `deck/packaging` and `stencil/packaging`, and
the same for `assets/`, is the answer — the move already made for `crates/`
and `apps/`, for the same reason.

It was not done with that move because **no gate runs these scripts**.
`cargo xtask scripts` parses every `.sh`, `.py` and `.ps1`; it does not execute
one. A release pipeline can be broken by a path change and stay green. Two
things resolve roots and would move with them:

- `packaging/common.sh` and `packaging/nightly-common.sh` compute
  `ROOT="$(dirname "$BASH_SOURCE")/.."`, which is the repository root today and
  would become the application's directory — the right answer for per-app
  packaging, but every `$ROOT/...` use has to be re-read against it, and some
  of them (`$ROOT/dist/web`) name things that stay at the repository root.
- `xtask/src/assets.rs` matches asset paths by prefix against
  `["assets/", "docs/images/", "docs/brand/", "examples/"]`. Per-application
  assets need that to match a segment rather than a prefix, or every row of
  `ATTRIBUTION.md` fails at once.

Do this move together with the import, when both applications' scripts exist
and can be exercised against each other, rather than blind on one.

### 2. Two revisions of craft-libs in one workspace — settled, cargo allows it

Oryn Deck pins craft-libs at `82ae5969…`; stencilcraft pins `351401b8…`. Both
are git dependencies on the same repository at different revisions, so this was
the blocker that could have vetoed the whole import. It does not: tested with a
two-crate workspace, one crate on each revision, both calling into
`craft-theme` so the dependency could not be optimised away.

    a v0.1.0 └── craft-theme v0.1.0 (…craft-libs?rev=82ae5969…)
    b v0.1.0 └── craft-theme v0.1.0 (…craft-libs?rev=351401b8…)

Both compile, and `Cargo.lock` records two sources. A revision is part of the
source id, so the two are different packages that happen to share a name.

What it costs: craft-libs is compiled twice, so build time and artefact size
grow, and a type from one revision is not the same type as its namesake from
the other. Neither matters while the applications only share the workspace. It
would matter the moment anything tried to pass a craft-libs value between them,
which nothing should.

Converging the two revisions is still worth doing eventually, but it is a
dependency upgrade of a whole application and belongs in its own change, not in
the import.

### 3. Translations come from a different craft-i18n revision

`craft-i18n.rev` in stencilcraft reads `3d38623b…`; Oryn Deck's catalogs were
vendored from `bfed1eb8…`. The catalogs live in one `i18n/locales` tree shared
by the suite, so the import has to decide whether to vendor the second
application's strings at its own revision beside ours, or move both to one.
`common.tsv` is shared; the per-application file is not.

## Order

1. Vendor the catalogs, settling (3). (2) is already settled: cargo allows it.
2. Move packaging and assets per application, settling (1), and run both
   applications' packaging scripts.
3. `oryn-rebrand apply`, then `scan`, then `licenses`.
4. Add `stencil/*` to the workspace members **last**. Until it builds, keeping
   it out of `members` leaves `main` green while the work is in the tree.
