# Where a second application goes

The design document left the workspace and crate graph to the builder. This is
that decision, and the measurement it rests on.

## The flat layout cannot hold a second application

Oryn Deck's crates sit at `crates/<name>`, the paths they had upstream. The
next application to import, stencilcraft, is laid out the same way, and five of
its crate directories have the same names as ours:

    engine   geom   mcp   pdf   ui-egui

They are different code with the same names: `geom` here is presentation
geometry, `geom` there is cutting-path geometry. Nothing can merge them, and
`crates/*` cannot hold both.

## The constraint that decides it

`oryn-rebrand` renames crate *names* and never the `crates/<name>` directory
paths, so that a later import from upstream lands on the same paths and the
diff is readable. That rule is what keeps re-importing affordable, and it is
worth more than any tidiness gained by renaming directories.

A per-application tree keeps it exactly:

    deck/crates/engine          deck/apps/oryn-deck
    stencil/crates/engine       stencil/apps/oryn-stencil

Each application keeps its upstream-relative paths; package names stay unique
because the rebrand already prefixes them (`oryn-deck-engine`,
`oryn-stencil-engine`). One cargo workspace at the root holds
`*/crates/*` and `*/apps/*`.

The alternative, flattening to `crates/deck-engine`, renames every directory
of every application and throws that rule away for nothing: the package names
are already unique either way.

## What it costs

Moving Oryn Deck is about sixteen crate directories and three application
directories, plus the paths in the root manifest, the layer table, and CI. It
is mechanical, git records it as renames, and the gate verifies it.

It gets more expensive with every application imported, and there is one in
the tree today. That is the argument for doing it before the second import
rather than after.
