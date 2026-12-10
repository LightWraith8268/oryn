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

Fixed by forking the 745-line crate that decides it into `deck/crates/container`.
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

## The published parity figure is inherited, not measured here

`docs/parity-checklist.md` first appears in the import commit. It was written
and scored by the team that published the original, against PowerPoint for Mac
16.113, and its header dates the last scoring to 2026-10-14 and credits a
"community PR wave" that is theirs. No Oryn commit has re-scored a row: the
four later commits that touch the file are rebrand repairs and the summary
guard.

What Oryn does guarantee is narrower than it looks: `cargo xtask parity`
recomputes the summary from the rows, two tests assert the published figure is
the one the checklist computes, and CI fails when they drift. That makes the
number *consistent*, not *verified*. The code is the same code, so 84% should
still hold, but nobody here has checked a row against PowerPoint.

This matters because the site's parity page is an argument about checkable
claims, and it read as though the checklist were ours. It now says whose
measurement it is and when it was taken. Rows get re-scored as the features
behind them are touched; the owner's month of real use is the gate that cannot
be inherited.

### A first sample, checked here

Twelve P0 rows marked Done were drawn from the checklist and put to the running
application, through its own control channel: start it with `--control`, ask
`engine.commands` for all 388, and require a registered command that could
deliver the row.

    slides duplicate/delete/hide · transition effect options and duration
    insert chart · open .pptx · unlimited undo/redo · cut, copy, paste
    built-in themes · font schemes · arrowheads · rotate and flip
    bullets and numbering · slide sorter

**Twelve of twelve corroborated.** Two looked missing at first and were not:
transition duration is a parameter of `transition.timing` rather than a command
of its own, and arrowheads are `head`/`tail` on `shape.line`, with six styles
and three sizes. Both were failures of the search, not of the application —
worth recording, because the next person to sample rows will write the same
two mistakes.

What this does and does not establish. It establishes that each sampled feature
exists and is reachable without a person at the keyboard, which also exercises
the house rule that a panel changes engine state only through a registered
command. It does not establish that any of them behaves as PowerPoint does;
that is what re-scoring a row means, and it still has not been done. A sample
of twelve out of 191 is a start on the problem, not an answer to it.

## The gate cannot see where a build lands

`cargo xtask wasm` type-checks the browser target; it never runs trunk, so it
cannot tell you that the build still goes where everything downstream expects.
Moving the applications under `deck/` moved the browser output with them:
`Trunk.toml` said `dist = "../../dist/web"`, which had meant the repository
root and now meant `deck/dist/web`. Nine gate steps passed on it.

Two things made that worse than a wrong folder. `.gitignore` ignores `/dist`,
anchored at the root, so the 163 MB build would have been committed. And
`packaging/web/package.sh` builds from an absolute path and then zips
`$ROOT/dist/web`, so the release zip would have been built from whatever was
left there — stale output, or nothing.

Both are fixed, and both now have a check that fails without the fix.
`oryn-deck-web` has two tests: one resolves `Trunk.toml`'s `dist` against the
crate and asserts it is the repository's own `dist/web` — lexically, so it
holds before anything is built — and one asserts the packaging script still
builds from this crate's path and zips that directory. `cargo xtask scripts`
no longer only parses: every `$ROOT/<path>` a shell script names must exist,
except under `dist/` and `target/`, which the scripts create. Put the old
values back and each fails, naming the file and line.

The lesson generalises: a path that leaves the crate is checked by nothing
that compiles. The ten source paths of that kind were found by grep before the
move; this one was found by running the build afterwards, which was the only
thing that would have found it — and the two checks above are what will find
the next one, including when packaging and assets become per-application.

## Upstream's identity reaches users through the dependency

**Status:** real, unfixable here. Needs craft-libs forked.

`oryn-rebrand scan` reads this repository. Everything below is in `craft-libs`,
which Oryn depends on by pinned revision, so no gate here can see it. These
were found by reading the dependency, which is the only way they can be found.

**The suite's default interface theme is called ArtCraft.** `craft-theme`
defines `SUITE_DEFAULT` as `craft.artcraft`, and the theme it names carries
`"name": "ArtCraft"`. That id is what gets written into a user's settings, and
the name is what a theme list displays.

This is the one of the three that cannot be supplied from outside.
`SUITE_DEFAULT` is a `const` and `suite_default()` is `pub(super)`, so there is
no argument to pass and no setter to call — unlike the agent folder and the
version pins, both of which took a value we could provide and are now ours. The
ways out are a fork of `craft-theme` (11,639 lines) or an Oryn theme of our own
selected at first run, which would put our id in the settings but still leave
their theme in the picker. A theme is a design decision about Oryn's own
appearance, so it is the owner's to make, not one to invent.

**Update pins lived in a folder named ArtCraft — fixed.** `craft-update`'s
`Pins::default_path` resolves to `<local data>/ArtCraft/versions/versions.json`,
a file shared on purpose: their launcher writes it and every one of their
applications reads it. Oryn is not in that arrangement, so reading it would
mean taking version decisions from another product's launcher, and an Oryn
launcher that ever wrote pins would write them into that product's folder.
`Updater::with_pins_path` is public, so the window now passes
`<local data>/Oryn/versions/versions.json`, with a test comparing it against
the inherited default. No fork needed, the same way the agent folder needed
none. Entries are keyed by application id and ours is not one their launcher
writes, so nothing crossed over in practice; this makes that true by
construction rather than by coincidence. The Flatpak grant that goes with the
inherited folder (`--filesystem=xdg-data/ArtCraft/versions:ro`) is not in our
packaging and should not be added; a grant for `xdg-data/Oryn/versions` belongs
with an Oryn launcher, if there is ever one.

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
- ~~`Documents/ArtCraft/Agents/<App>`~~ — **fixed**, and it was worse than a
  name. See "The default agent folder was missing, not just misnamed" below.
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
`deck/crates/ui-egui/src/lib.rs`. It was caught by a compile error, not by a gate.

## Rebrand damage found by looking for a space inside an identifier (fixed)

The fork's recurring defect: upstream wrote one word where Oryn writes two, and
the rebrand substituted the two-word name into places where a space ends the
token. None of these files is compiled, so each failed silently.

- **A PostScript name with a space in it.** `deck/crates/fonts/tests/fixtures/`
  carried `Oryn DeckLegacy-Regular` and `Oryn DeckLegacy-Semibold` as name ID 6
  in two test fonts, and in `make_legacy_font.py` which generates them. The
  OpenType spec restricts that name to printable ASCII without space. Caused
  earlier in this work by patching the font binaries in place, where the
  substitution was length-preserving and so looked safe. Both fonts are now
  rebuilt from the generator as `OrynDeckLegacy-*`; the family names, which may
  contain spaces and are what the tests look up, are unchanged.
- **A dead link to a process this project repudiates.** The parity checklist's
  headless summary linked an RFC in `craft-contrib` — one of the unlicensed
  upstream repositories AGENTS.md puts off limits — with the organisation
  rewritten to ours, so it pointed at a repository that will never exist. The
  link is gone from `xtask/src/parity.rs`, which generates that line; the
  scheme it described is kept and documented in the sentence itself.
- **Repositories we do not host.** The rebrand rewrote `storytold/<repo>` to
  `oryn-apps/<repo>` throughout the inherited documents, so they claimed this
  organisation hosts upstream's shared libraries, their egui and winit forks,
  their actions repository and their corpora. Corrected in `docs/gaps.md` and
  `docs/localization-parity.md` by naming no repository; corrected in
  `docs/egui-037-migration-plan.md` and `docs/nightly-release-preparation.md`
  by restoring the real names and adding a header to each saying whose work the
  document records. Those two are in the manifest's `ours` for that reason.

**A guard, not a defect.** The parity figure on the site was copied by hand
from the checklist, and nothing compared them: a later `cargo xtask parity`
that moved the number would have left the published one behind, which is
exactly the overstatement the project promises not to make. Two tests in
`xtask/src/parity.rs` now hold the line — the published figure must equal the
computed one, and no application may publish a non-zero figure without a
checklist that computes it.

## The site job failed CI on an honest number (fixed)

`.github/workflows/ci.yml`'s site job guarded the ledger with
`grep -rE '>(100|9[0-9]|8[0-9])%<' site/dist/index.html` and failed the job on
a match. A text search cannot tell a measured 84% from an invented one, so the
guard fired on the real, computed figure as soon as Oryn Deck's parity passed
80, and that job had been failing on every push since. The guard is replaced by
the two tests in `xtask/src/parity.rs`, which compare the published figure to
the computed one instead of judging how large it is.

Found by reading the workflow, not from a red badge. Worth saying plainly: CI
had been red for a reason nobody looked at.

## The browser build leaks the build machine's paths to the console

Verified by running it: `trunk build` in `deck/apps/oryn-deck-web`, served locally,
opened in a browser. Oryn Deck starts, the loading element is replaced, the
eight-slide sample renders with its ribbon, slide panel and speaker notes, and
the console reports no errors. That is the first time this target has been run
rather than type-checked; `cargo xtask wasm` only runs `cargo check`.

Among the nine warnings it prints, seven come from craft-libs' command board
and carry the absolute path of the machine that built the wasm:

    C:\Users\<user>\.cargo\git\checkouts\craft-libs-.../crates/ui-contract/src/runtime/commands/board.rs:1244

Rust's `file!()` records the compile-time path, and a dependency's path includes
the builder's home directory. Anyone who opens developer tools on a published
build reads the name of the account that built it. Not a crash and not a leak of
anything the program handles, but it is the builder's name on a public page.

The fix is `--remap-path-prefix` on the release builds, which has to name paths
that differ per machine, so it belongs with the release pipeline rather than in
a local `.cargo/config.toml`. Recorded here rather than half-done.

The seven warnings themselves ("the app catalog defines edit.copy, which a
linked command set defines") are upstream's own: the app and a linked command
set both define the same seven commands, and the set's definition wins. They
are informational and the behaviour is deliberate upstream.

## The default agent folder was missing, not just misnamed (fixed)

Listed above as a branding leak. Measuring it showed a broken feature
underneath, from the same cause as every other defect in this fork: a product
name with a space in it.

`craft::control::agents::default_folder(app_name)` builds
`Documents/ArtCraft/Agents/<app_name>`, and refuses any `app_name` that is not
a single plain path component — ASCII letters, digits, `-` and `_` only. Our
`APP_NAME` is `"Oryn Deck"`. The space fails that check, so the call returned
`None` and Oryn Deck shipped with **no default agent folder at all**: an agent
whose read and write folders the person had not set by hand was refused
outright, rather than being given the folder the documentation promised. The
doc comment on `APP_NAME` had been rebranded to claim `Documents/Oryn/Agents/
Oryn Deck`, so the source asserted the behaviour it did not have.

Proved before fixing, by calling the inherited helper both ways:

    APP_NAME="Oryn Deck" -> None
    "DeckCraft"          -> Some(".../Documents/ArtCraft/Agents/DeckCraft")

There were two call sites, not one: the MCP server and the window's own agent
panel, each with its own copy of `APP_NAME` and each calling the inherited
helper. Both were broken, and fixing one would have left the window and the
server disagreeing about where files go. The folder now lives once, in
`deck/crates/engine/src/agent_folder.rs` (L5, below both), parents
`["Oryn", "Agents"]`, with four tests: the folder exists at all, it is under our
own name, the home folder stands in where there is no Documents folder, and a
relative system folder is refused. In a browser there is no Documents folder, so
the wasm build answers `None` — which is what the desktop does when the system
names no folder either.

No fork of craft-control was needed: `AgentSettings::folders_with` already takes
the default as an argument and our code already called it. Only the value we
passed was upstream's.

The `agent_folders` tool's description was the inherited constant too, which
names `Documents/ArtCraft/Agents`: our users' agents were told to look in a
folder our users have nothing in. `deck/crates/mcp/src/tools.rs` now carries our own
wording, guarded by a test that compares it against the inherited constant —
which states the regression without writing the other product's name in
product source, where the brand gate forbids it.

Still open from that list: the `not a DeckCraft file` error and the
"ArtCraft Launcher › Settings › AI agents" guidance, both inside craft-libs.

## The brand gate checks two product names, and the suite has twenty-two

`manifests/oryn-deck.toml`'s `forbidden` list holds `ArtCraft`, `DeckCraft`,
their case variants, `storytold`, `getartcraft` and the two `storyteller`
domains. The suite this was forked from has about twenty other applications,
and none of their names is on that list, so the gate has never looked for them.

A sweep for the sibling names turns up six places in product source, all
comments, all accurate provenance written upstream:

| Where | What it says |
|---|---|
| `deck/crates/ppt/src/cfb.rs` | ported from another application's clean-room CFB reader, naming the crate |
| `deck/crates/media/src/lib.rs`, `deck/crates/media/Cargo.toml` | the video decoders and the audio dependency came from the suite's video editor |
| `deck/crates/ui-egui/src/uifonts.rs` | the IME and caption fallback came from the word processor |
| `deck/crates/ui-egui/src/agents.rs` | the Preferences page title follows the photo editor's |
| `deck/apps/oryn-deck/src/main.rs` | a macOS hang seen in another application's smoke test |

**Left as they are, deliberately.** The written rules forbid a trademark in a
*feature name* and in user-facing text; these are comments no user sees, they
state where code came from, and one names a real crate that a vaguer wording
would make unfindable. Naming the product this fork replaces is a different
matter — that one risks reading as continuity — and it stays on the list.

**An owner's call, not a gate's.** If the project wants the stricter posture
(no sibling product named anywhere in source), the names go on the `forbidden`
list and those six comments get reworded. Recorded here so the choice is made
rather than inherited: today the rule and the gate agree, but only because the
rule is narrower than it first reads.

**And the strict posture is not available for the whole suite.** Preparing the
second import settled that. Oryn Stencil edits vector paths through
VectorCraft's engine, so `vectorcraft-engine`, `-geom`, `-pathops` and `-text`
are not mentions to be reworded: they are the names of packages cargo has to
resolve. They are protected in `manifests/oryn-stencil.toml`, which means a
sibling product's name will survive in an Oryn application's manifests and lock
file by necessity, not by oversight.

That changes the shape of the question. It is no longer "do we forbid the
sibling names" but "which appearances are a dependency and which are a
decision": a package name cargo resolves, against a product named in prose. A
`forbidden` list cannot tell those apart, which is why this stays an owner's
judgement with the facts written down rather than a rule a gate enforces.

## CI's gate job takes over an hour

`xtask ci` on a GitHub ubuntu runner has been measured at 44 minutes with a
warm cache and over 80 minutes without one, all inside a single step: format,
clippy on every target, the whole test suite, doctests, the asset and script
checks, layering, and a wasm check, in sequence on two cores. The default job
timeout is six hours, so it is slow rather than failing, and the other six jobs
finish long before it.

It is one step because `cargo xtask ci` is one command, and that command is the
right thing for a person to run locally. In CI the same work could run as three
jobs — clippy, tests, and the cheap checks with wasm — against the same cache,
and report in roughly the time the longest takes. Nobody should have to wait an
hour to learn that `cargo fmt` was not run.

Not changed here: splitting the job trades the one-command guarantee for
parallelism, and which matters more is the owner's call. Recorded with the
measurement so the choice has a number behind it.

**And every push runs the whole thing, even when it is already out of date.**
The workflow's concurrency group is
`ci-${{ github.event_name == 'pull_request' && github.ref || github.run_id }}`
with `cancel-in-progress` only for pull requests. On a push the group is the
run id, which is unique, so no push ever supersedes another: five pushes in an
evening are five complete runs of seven jobs, each carrying that gate, and on a
private repository those minutes are billed. The result for the commit that
matters — the newest one — arrives last, behind the ones it replaced.

That is a real choice, not an oversight: a per-commit result is what you want
when bisecting a failure later. Changing it is one line (group by
`github.ref` on pushes too, and cancel in progress), and it is the owner's to
make now that the cost has a number: this session alone queued five runs.

## The inherited checklist understates the code, in at least five rows

The worry about the published figure was that it might be too high. Checking it
turned up the opposite, which is worth as much care.

Fifteen rows are marked Missing. Putting each to the running application's 388
commands, then reading the code behind every hit and dating it against the
upstream history, five of the fifteen do not describe the code we have:

| Row, as marked `M` | What is actually there | Why the row says otherwise |
|---|---|---|
| Remove background | `picture.removeBackground`, 249 lines, a classical matte | Present a day before the scoring; the row is simply wrong |
| Designer layout suggestions (offline) | `design.applyIdea`, 560 lines, 14 commits | Same — present at scoring |
| Icons, 3-D models, stock content | `insert.icon`, `insert.icons` | Icons were present at scoring. 3-D models and stock content are genuinely absent, so the row is partial, not missing |
| Handout and Notes masters | `view.handoutMaster`, `handout.placeholders`, 510 lines | Landed 2026-10-26, twelve days *after* the scoring. Stale, not wrong |
| Print (slides, handouts, notes, outline) | A 392-line print pane: Full Page Slides, Notes Pages, handouts at 1, 2, 3, 4, 6 and 9 per page, slide scope and ranges, printed through a PDF handed to the system viewer | Landed after the scoring. Three of the four the row names are there; only outline is not |

So the 84% is a floor rather than a ceiling, and `docs/gaps.md` still carries a
section saying there is no printing.

**Nothing here was re-scored.** `cargo xtask parity` computes the summary from
the rows, and the house rule is that a parity number is never hand-edited up —
a row is re-scored by the person who works through the feature and finds it
good, not by an agent that found a command with a promising name. Two of these
need a judgement a reader has to make: whether handout masters are complete
enough to call done, and whether printing through the system PDF viewer is
parity with a print dialogue. That judgement is the owner's.

### How it was checked, so it can be repeated

    oryn-deck --sample --control <port> --control-token <64 hex>
    oryn-deck-cli app --port <port> --control-token <tok> --method engine.commands

Then, for each candidate: find the id in `deck/crates/engine/src/cmd/` or
`deck/crates/ui-egui/src/`, read it, and date it with
`git log --reverse upstream-deckcraft/main -- <path without the deck/ prefix>`.

That last command needs upstream's history, and the remote was fetched shallow
on import — one commit, so every `git log` against it returned the import date
and looked like an answer. `git fetch --unshallow upstream-deckcraft` fixes it:
16 MB, 3,126 commits, and `.git` grows from 6 to 22 MB. Worth knowing, because
`docs/upstream.md` rests its case for never renaming a directory on exactly
this history being minable, and until now it was not.
