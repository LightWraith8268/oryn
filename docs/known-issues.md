# Known issues

Things that are broken and not yet fixed, with what is actually known about
each. A failure that is only suspected to be pre-existing is written as
suspected; one that has been checked says so and gives the evidence.

## Saved documents carry upstream's media type

**Status:** real, unfixable here. Needs craft-libs forked.

Every `.oryndeck` file Oryn Deck writes contains a `mimetype` entry reading
`application/vnd.storyteller.deckcraft+zip`. The document extension is ours and
the application is ours, but the media type stamped inside each file still
names upstream's vendor and product.

**Why it survived the rebrand.** The constant is not in this repository:

```
crates/deckcraft-format/src/lib.rs:24
    pub const MIMETYPE: &str = "application/vnd.storyteller.deckcraft+zip";
crates/deckcraft-format/src/lib.rs:141
    z.add(MIMETYPE_ENTRY, MIMETYPE.as_bytes(), Stored)
```

Both lines are in `craft-libs`, which Oryn depends on by pinned revision and
does not rewrite. `crates/format` only re-exports the constant. The brand gate
scans this repository's source, so it cannot see a trademark that lives in a
dependency — the same blind spot that hid the inherited updater identity, and
caught here by reading the dependency rather than by any check.

**What it is not.** It is not a compatibility problem. `sniff` accepts both
this media type and the earlier `...slidecraft+zip` one, which is why documents
written by the application this was forked from open correctly.

**Fixing it** means forking `craft-libs`, which `docs/upstream.md` already
lists as planned work. When that happens the writer should emit Oryn's own
media type and the reader should accept all three, so that documents already
saved by this build keep opening.

**Also affected:** `EXTENSION` in the same crate is still `"deckcraft"`. No
code in this repository reads it — the save paths use their own literals — so
nothing currently writes a wrongly-named file, but anything that starts using
that constant would.
