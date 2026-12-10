# Known issues

Things that are broken and not yet fixed, with what is actually known about
each. A failure that is only suspected to be pre-existing is written as
suspected; one that has been checked says so and gives the evidence.

## Fixed: saved documents carried upstream's media type

Every file the application saved was stamped
`application/vnd.storyteller.deckcraft+zip`, and its manifest named the format
`deckcraft`. A media type outlives any release: it is written into the file
and travels with it, so each document a user created claimed to belong to the
application this one was forked away from.

Fixed by forking the 745-line crate that decides it into `crates/container`.
What we save now carries `application/vnd.orynapps.oryn-deck+zip` and the
format `oryn-deck`. Documents written by DeckCraft and SlideCraft still open,
because their media types and format names are read and never written — the
pattern upstream itself set when it renamed SlideCraft, and the one this fork
follows.

Nothing else about the container changed: the golden package has the same
seven entries, in the same order, with the same bytes apart from those two
fields.

## Fixed: three release pipelines had scripts that did not parse

The rebrand replaced a product name with one that has a space in it. Inside a
Python keyword argument that is a syntax error, so `nightly_plist.py` could not
be imported at all; inside a shell `for` list it split one plist key into two
that do not exist, and inside two `[[ ]]` comparisons it was a syntax error, so
`nightly-lib.sh` could not be sourced. The whole macOS nightly pipeline would
have failed at the first step.

The Windows packaging script was broken the same way: `Add-Type -Namespace
Oryn Deck` and `[Oryn Deck.Shell]::ExtractIconEx` put a space inside a .NET
namespace, so `package.ps1` did not parse either. It is `OrynDeck` now.

Neither file is compiled, and nothing in the gate read them, so this survived
the import, a full green run and a release-readiness pass. `cargo xtask
scripts` now parses every shell, Python and PowerShell file in the tree, and is
part of `cargo xtask ci`. Each of the three was checked by putting its own
defect back and watching the step fail on it.

PowerShell is checked where `pwsh` is installed and reported as unchecked
where it is not; bash and Python are required, because a build needs them
anyway. The XML, plist, wxs and YAML files were checked by hand at the same
time and all parse.

The custom plist keys are `OrynDeckVersion` and `OrynDeckBuildCommit` now,
with no space, and the comparisons against the executable name are quoted.

## Fixed: the nightly Flatpak claimed to be the stable application

`flatpak-bundle.sh` builds the nightly bundle by rewriting the stable
manifest's application id. The pattern it matched on was written out in full,
and the rebrand rewrote the half of it that was a product name, leaving a
pattern that matched nothing. The nightly manifest kept `id:
com.orynapps.oryn-deck` and installed files under that name, while the staging
step beside it had already renamed them to the nightly's — so the bundle
either failed on a missing file or installed over the stable application. The
script's own check covered three lines of the manifest, none of them the id.

The pattern is built from the id variable now, so a rename cannot break it
again, and the check covers the id.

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
