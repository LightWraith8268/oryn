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

## Upstream's identity reaches users through the dependency

**Status:** real, unfixable here. Needs craft-libs forked.

`oryn-rebrand scan` reads this repository. Everything below is in `craft-libs`,
which Oryn depends on by pinned revision, so no gate here can see it. These
were found by reading the dependency, which is the only way they can be found.

**The suite's default interface theme is called ArtCraft.** `craft-theme`
defines `SUITE_DEFAULT` as `craft.artcraft`, and the theme it names carries
`"name": "ArtCraft"`. That id is what gets written into a user's settings, and
the name is what a theme list displays.

**Update pins live in a folder named ArtCraft.** `craft-update`'s
`Pins::default_path` resolves to `<local data>/ArtCraft/versions/versions.json`,
and the Flatpak grant that goes with it is
`--filesystem=xdg-data/ArtCraft/versions:ro`. This is worse than a name: the
file is *shared*. An Oryn application and an ArtCraft application installed on
the same machine read and write the same pins, so pinning one could move the
other's version track.

**Installer working directories are named after upstream.** `craft-update`'s
install paths use `.artcraft-launcher-`, `.artcraft-launcher-staging-` and
`.artcraft-launcher-backup-` for the directories it creates while updating.

**Not affected:** the LaTeX exporter in `craft-latex` stamps every file it
writes with `% Written by WordCraft (https://getartcraft.com/...)`, but Oryn
Deck does not depend on that crate.

**Why this matters more than the names.** Two of these are shared state, not
cosmetics. Until craft-libs is forked, an Oryn application and an ArtCraft
application on one machine are not properly separate programs.

**Found in the shipped binary.** Scanning `target/release/oryn-deck-cli.exe`
for upstream's names turns up twenty, none of them from this repository:

- `not a DeckCraft file: {0}` — the error shown when a file cannot be opened.
  A user who opens the wrong file in Oryn Deck is told about DeckCraft.
- `Documents/ArtCraft/Agents/<App>` — where agent and MCP support reads and
  writes files, in the user's own Documents. The path is built from
  `DEFAULT_FOLDER_PARENTS = ["ArtCraft", "Agents"]` in craft-control, and is
  also the folder an MCP tool description tells a connected agent to look in.
- "otherwise check that AI agents are on in ArtCraft Launcher › Settings ›
  AI agents" — guidance shown to our users, naming a product we do not ship
  and that they will not have installed.

**A consequence of the fix next door.** The translation catalogs now live in
`i18n/locales`, with the product names rewritten. A catalog row's key is the
English string as the code spells it, so the rows whose English comes from
craft-libs — the agent panel's among them — no longer match, and those strings
fall back to English. They were not translated before the fork either, since
nothing read the catalogs at all under the renamed file; forking craft-libs is
what makes them translatable, and the same work removes the names above.

**Deliberately left alone:** the XML namespaces `urn:deckcraft:theme:...`,
`deckcraft-comment:` and `deckcraft-table-style:`, which appear in the
extension parts of PPTX files. Those are interoperability identifiers, like
the media type: changing them would break round-tripping with files upstream
has already written. They are a format we read and write, not a name we use.

**Related:** the inherited updater identity, which pointed Oryn Deck's updater
at upstream's release feed, was the same kind of defect and is fixed in
`crates/ui-egui/src/lib.rs`. It was caught by a compile error, not by a gate.
