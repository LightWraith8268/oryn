# Where a second application goes

The design document left the workspace and crate graph to the builder. This is
that decision, the measurement it rests on, and a note that it has been
carried out.

## The flat layout could not hold a second application

Oryn Deck's crates arrived at `crates/<name>`, the paths they had upstream. The
next application to import, stencilcraft, is laid out the same way, and five of
its crate directories have the same names as ours:

    engine   geom   mcp   pdf   ui-egui

They are different code with the same names: `geom` here is presentation
geometry, `geom` there is cutting-path geometry. Nothing can merge them, and
one `crates/*` cannot hold both.

## The constraint that decided it

`oryn-rebrand` renames crate *names* and never the `crates/<name>` directory
paths, so that a later import from upstream lands on the same paths and the
diff is readable. That rule is what keeps re-importing affordable, and it is
worth more than any tidiness gained by renaming directories.

A per-application tree keeps it exactly:

    deck/crates/engine          deck/apps/oryn-deck
    stencil/crates/engine       stencil/apps/oryn-stencil

Each application keeps its upstream-relative paths; `deck/` is a prefix, not a
rename, so `git log -p upstream-deckcraft/main -- crates/model` still answers
for upstream and `git log -p --follow -- deck/crates/model` for us. Package
names stay unique because the rebrand already prefixes them
(`oryn-deck-engine`, `oryn-stencil-engine`). One cargo workspace at the root
holds `*/crates/*` and `*/apps/*`.

The alternative, flattening to `crates/deck-engine`, renames every directory of
every application and throws that rule away for nothing: the package names are
already unique either way.

## What it cost

Sixteen crate directories and three application directories moved, which git
records as renames. The root manifest's members and path dependencies, the
rebrand manifest's globs, this repository's own documentation and four
packaging files were repointed.

Ten source files needed a level added to a relative path, because they reach
out of the crate to something that stayed at the root: `assets/`, `packaging/`,
`i18n/` and `contributors/` are shared or application-named already, and moving
them would have rewritten every row of `ATTRIBUTION.md` for no gain. The layer
checker needed nothing: it keys on crate names, not paths.

Three documents were deliberately left alone, because the paths in them are not
ours: the inherited egui migration plan, the fork's own planning record, and
the lines in `upstream.md` that name paths in upstream's repository.

It would have cost this much again for every application already imported, and
there was one. That was the argument for doing it before the second import
rather than after.
