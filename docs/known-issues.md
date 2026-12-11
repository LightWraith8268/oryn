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

## The inherited checklist understates the code, in at least six rows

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
| Print (slides, handouts, notes, outline) | A print pane offering Full Page Slides, Notes Pages, Outline, and handouts at 1, 2, 3, 4, 6 and 9 per page, with slide scope and ranges, printed through a PDF handed to the system viewer | Landed after the scoring. Three of the four the row names were there; the fourth, outline, was written on 2026-12-10 and is described below |

A sixth, found later the same way: **Equations** is marked Missing, and the
document model carries an inline equation run that keeps the OMML as XML with
its linear form as text (`deck/crates/model/src/text.rs:580`), which
`deck/crates/pptx/src/convert.rs:804` maps in both directions. A deck with
equations in it opens, saves and keeps them. There is no equation editor and
no mathematical typesetting, so the row is partial, not missing — the
difference matters to anyone deciding whether opening a file here will lose
their work.

So the 84% is a floor rather than a ceiling, and `docs/gaps.md` still carries a
section saying there is no printing.

The rows that are right are worth naming too, because they show the house rule
working. Password protection is marked Missing, and
`deck/crates/engine/src/cmd/file.rs:169` detects such a file and refuses it
with a message that says exactly what it cannot do and that it cannot do it
*yet*. Insert screenshot, .odp and screen recording are absent with nothing
pretending otherwise; `file.rs:505` names `.odp` and `.svg` as extensions the
application does not write.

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

## The checklist is eight weeks behind the code, and its denominator is not PowerPoint

The checklist was scored on 2026-10-14. The fork was taken on 2026-12-09.
Between those dates, 33 command files were added under
`crates/engine/src/cmd/` upstream — some are splits of files that already
existed, several are features. The checklist saw none of it.

The clearest case is SmartArt, which the summary table scores at **50%** and
whose two rows are both marked Partial. What is actually in the tree:

- 16 commands: insert, text pane, edit text, add and remove shape, promote,
  demote, change layout, convert to and from text, convert to shapes, insert
  picture in diagram, styles, change colours.
- 28 layouts — list, blockList, hBulletList, process, chevron,
  verticalProcess, stepUp, cycle, blockCycle, radial, hierarchy, pyramid,
  invertedPyramid, matrix, titledMatrix, pictureList, pictureCaption,
  pictureProcess, pictureHList, timeline, venn, target, textCycle,
  continuousCycle, horizontalHierarchy, gridMatrix, gear, funnel.
- 9 styles: flat, subtle, intense, outline, polished, inset, cartoon, powder,
  brick.
- 2,377 lines, in seven files that all landed after the scoring date.

The row reads "Insert SmartArt (lists, processes, cycles, hierarchy)". All four
are there, along with twenty-four more.

### The denominator is upstream's list, not Microsoft's

Photo Album is 909 lines and a full command — pictures or a dialogue, seven
layouts, three frame styles, captions, greyscale, a theme. PowerPoint has the
feature. **The checklist has no row for it.**

That matters for how the figure is read. "84% of PowerPoint" is really 84% of
the 191 rows someone else chose to write down, and those rows are not a
complete map of PowerPoint — they miss at least one feature this application
implements, so they presumably miss others it does not. A percentage is only
as honest as its denominator, and this one is inherited too.

### Searching the checklist is easy to get wrong

Three "no row for this" findings in the first pass were false, from one
mistake: `grep -E` was given `a\|b`, where `\|` is a literal pipe rather than
alternation, so the pattern matched nothing and the empty result read as an
answer. Slide size, East Asian text, freeform tools and edit points all have
rows. Photo Album has none, and that survived the recheck because it was found
with basic regex, where `\|` *is* alternation.

Two rules, then, for anyone extending this work. Alternate with `|` under `-E`
and `\|` without it, and never read an empty result as a finding until the same
question has been asked a second way. A search that fails looks exactly like a
search that succeeded and found nothing.

One row to look at, found on the way and not resolved: Edit points is marked
Partial, and `shape.editPoints`, `shape.points` and `shape.segmentType` exist
over 250 lines, with straight and curved segments. Whether that is complete is
the kind of judgement a person makes with the mouse.

## Inserting an SVG now says what it did not do

**Fixed 2026-12-10.** The section below records the finding; this records what
was done about it.

The insert still accepts the SVG. Refusing it would take away a placeholder
that people use deliberately, and the file is kept whole, saved whole and
written back to a .pptx whole — only the drawing is missing. What changed is
that the command no longer reports a plain success. Its result carries a
`note`:

> SVG isn't drawn yet: the picture is kept and saved, shown as a placeholder.

It is one line because the status line truncates: the first wording was 124
characters and the window showed "…and saved whole, but on…", cutting off the
half that says what will be on the slide. Seventy-five fits.

The note is part of the command's result, so automation and the CLI see it, and
`SlideApp::run` turns any result's `note` into a notice, so a person inserting
a picture from the ribbon sees it too. `insert.photoAlbum` carries the same
note when any of its pictures is one. Three tests: a PNG insert carries no
note, an SVG insert does, an album holding one does, and a window test watches
the notice appear with the word SVG in it.

The channel is general — any command that does less than its name suggests can
now say so in a `note` — but only these two use it. Drawing the SVG properly
is still open, and still the owner's call: it means adding `resvg` (MPL-2.0,
GPL-compatible).

## Inserting an SVG succeeds and draws a grey box with an X

`SVG pictures` is marked Missing, and that is accurate: the decoder in
`deck/crates/render/src/images.rs` handles BMP, GIF, JPEG, PNG, TIFF and WebP,
and nothing rasterises SVG. What is not accurate is what happens when you try.

- `deck/crates/engine/src/cmd/insert/picture.rs:73` recognises an SVG, by
  extension or by `<svg` in the first 512 bytes, and types it
  `image/svg+xml`.
- `deck/crates/engine/src/cmd/insert/album.rs:329` goes further: its check
  rejects anything `decode_image` cannot read, *unless* the content type is
  `image/svg+xml`, which short-circuits the test. An SVG passes a check whose
  purpose is to reject pictures that cannot be drawn.
- At paint time `deck/crates/render/src/paint.rs:213` cannot decode it and
  calls `missing`, which fills the box light grey and strokes a diagonal cross
  through it.

So the command reports success, automation sees success, and the slide shows a
broken-image marker. The renderer is being honest; the insert path is not. The
house rule is that partial behaviour is never presented as success, in the
interface and in automation results alike.

Two ways to settle it, and the choice is a product decision rather than a
cleanup:

1. Refuse an SVG at insert, with a message that names the format and says it
   is not supported yet. Honest immediately, and it takes away something that
   currently half-works — a placeholder does hold the position and the crop
   for a file you mean to convert.
2. Rasterise it, which makes the row Done and adds a dependency (`resvg` is
   Mozilla Public Licence 2.0, compatible with GPL-3.0-or-later, so this is
   open to us).

Left alone deliberately: option 1 removes a capability and option 2 adds a
dependency, and neither is an agent's call at three in the morning.

### What the check found later, correcting the paragraph that follows

The paragraph below said the "Open P0 items" line holds up. Checking further
showed it does not, and the reason is worth more than the conclusion: that
check matched command names, and three of the entries are things a command list
cannot see — two interface features and a clipboard. Looking for them properly:

- **Contextual tabs** are all there. `ribbon.rs:68` adds Shape Format for a
  shape, group, connector or text selection; Picture Format for a picture;
  Table Design and Layout for a table or a cell; Chart Design for a chart; and
  Diagram, Playback, Slide Master and Notes Master besides. Picture Format was
  watched appearing in the running application when a pasted picture was
  selected.
- **The Format Shape pane** is 625 lines with Fill, Line, Dash, Picture, Text
  Box, Columns, Margins and Text Fill, reachable from the canvas's context
  menu.
- **Image paste on Windows (#1414)** does not reproduce. A 64×64 PNG was put on
  the Windows clipboard, the application was started with `--control`, and a
  synthetic Ctrl+V was injected as window input: the document went from no
  media to one item, `Pasted image.png`, 412 bytes, and the screenshot shows
  the picture on the slide, selected, with the Picture Format tab open. The
  cause the gap list records — the desktop build omitting eframe's `clipboard`
  feature, so egui simulated one — is gone: `deck/apps/oryn-deck/Cargo.toml`
  enables it, and the paste path reads pictures through craft's platform
  clipboard rather than egui's. The gap text asks for exactly this re-test.

Three of the entries below are still accurate, and they are the ones that carry
their own qualifiers. What was wrong with the earlier check was its method, not
its optimism: a search over command ids answers a question about commands, and
then quietly answers a different question badly.

### What the check did not find

Its entries carry
their own qualifiers, and they are accurate: font support really is limited to
Regular, Bold and Italic faces; audio and video really do play except for WMA
and WMV. Presenter view is
marked Partial and has all three things its row names — notes with adjustable
size, a pausable elapsed timer, a next-slide preview in its own window — but
nothing places it on a second display, which is a separate row and genuinely
missing, so you cannot actually present with it. Partial is the right word.

So the errors are concentrated in the rows marked Missing, where six of fifteen
are wrong or stale, and in the summary scores above them. The Done rows and the
open-P0 line can be read as written.

## The outline print layout, added 2026-12-10

The print row named four things and had three. The fourth is now there:
`PageLayout::Outline` prints the deck's text rather than its slides — each
slide's title at the margin with its body paragraphs indented beneath, running
onto as many paper pages as the text needs.

Three decisions worth recording, because each could have gone another way.

**The text comes from `oryn_deck_format::slides_to_outline`**, the same
function behind the outline view and an outline export, rather than being read
off the model again in the PDF crate. One authority means the three can never
disagree about what an outline is — including the parts that are arguable, such
as table text appearing as a flattened line. If that is wrong it is now wrong
in one place.

**Pagination is a pure function, `oryn_deck_pdf::outline_layout`**, taking a
presentation, the slides wanted and the paper size, and returning where every
line goes. It measures with the real font and holds no PDF state, so the print
preview paginates by calling it rather than by guessing — the preview shows the
very lines the PDF will carry, at the same indents. A preview that counts pages
differently from the export is a lie that is hard to notice.

**A page break never splits a title from nothing.** A title gets air above it
unless it begins a page, and a line that will not fit starts the next page
whole; a word wider than the page is left whole rather than cut.

Checked by: two tests on the exported PDF (twenty short slides need fewer than
twenty pages, and a hundred and fifty titles need more than one), two on the
text itself (which slides contribute which lines, and that wrapping breaks
between words), the app's own print pane screenshotted through the control
channel, and an export from the running application — 8 slides to a single
page, carrying 35 text-showing operators and a ToUnicode map, so the text is
selectable and searchable rather than a picture of text.

Not re-scored. Whether the row is Done now turns on whether printing through
the system PDF viewer is parity with a print dialogue, which is the same
judgement flagged above, and it is the owner's.

## Macro decks open; saving silently dropped their macros

`docs/gaps.md` says macro-enabled decks "can't be opened even to view". That is
wrong, and the evidence beside it does not support it: it points at
`export_as`, which is about saving. Opening is decided by sniffing the package,
not by its extension, so a `.pptm` has always opened.

What actually happened was worse and quieter. A macro deck opened with no
remark, and saving wrote a package with no VBA part. Edit a macro deck, save
over it, and the macros were gone with nothing said at any point.

Now `oryn_deck_pptx::has_macros` answers the question — a VBA part, or a
macro-enabled content type in `[Content_Types].xml` — and opening such a file
says: *This presentation contains macros. Oryn Deck doesn't run them, and they
are left out of anything it saves.*

Saying it needed a channel that did not exist. Everything the opener had to
report was damage, and reporting damage renames the document "(Repaired)".
A macro deck is not damaged, so `Damage` gained `notes`, which say something
about a file that opened whole and never rename it. `lost_something` is the
distinction, and a test holds the line: opening a macro deck leaves a notice
and does not make it a repaired copy.

Still open, and bigger than this change: that notice is English, in the engine,
like every other message on this path, and the house rule is that user-facing
text goes through the translation system with English as the key. The engine
crate has no access to it, and the interface shows what the engine hands it
verbatim (`files.rs:560`). Fixing it means deciding where such messages are
built, which is a design question rather than a cleanup, and it affects every
message the opener produces, not only this one.

## The close prompt was real but untested

`docs/gaps.md` calls closing an edited presentation without asking "the worst
kind of bug for a presentation app" and a beta blocker. The prompt exists —
File › Close and Ctrl+W ask Save, Don't Save or Cancel, as Quit does — so the
section is stale, fixed upstream after it was written.

What was true is that nothing held it there. The suite tested Quit's prompt
across several documents and recovery files, and never tested closing one.
Two tests now cover it: an edited presentation is asked about and stays open
while the question stands, then closes on Don't Save; a saved one closes with
no question at all. Removing the one line that starts the prompt makes the
first fail, which is the only way to know a test is doing anything.

## Two more gap sections checked: one right, one half right

**"PDF export rasterizes slide artwork" is correct.** Each slide is placed as
an image with invisible glyphs laid exactly over the rasterised text, which is
what makes a slide PDF searchable without being vector. `raster_scale` and a
64-megapixel ceiling are right there in `deck/crates/pdf/src/lib.rs`. The one
exception is new: an outline page is drawn as real text with an embedded font,
so it is the only page this program writes that is not a picture of itself.

**"Font weights beyond Regular, Bold and Italic" is half right.** The evidence
says "the font database maps a family to four faces", and the database does
nothing of the sort: it reads each file's own style names, enumerates variable
fonts' named instances up to a ceiling of 4,096 faces, and builds legacy
`Family Weight` pairs for anything that is not regular or bold. Asked what it
has, it answers `Inter: ["Regular", "SemiBold", "Bold", "Italic"]` and
`Lato: ["Regular", "Bold", "Italic"]`.

So SemiBold resolves today, and the limit is partly what the bundled font set
carries rather than what the code can express. That does not make the row Done
— a template asking for Light or Medium still gets something else, and whether
the interface lets a person choose SemiBold is a separate question this did not
answer — but "maps a family to four faces" is not why.

No test was added for this. What it would assert is which faces a bundled font
file happens to contain, and the rule here is to test behaviour rather than
library or asset contents. The probe that produced the two lines above was
removed, and `deck/crates/fonts/src/lib.rs` is byte-for-byte as it was.

## Media playback options do survive a round trip

`docs/gaps.md` has "Round trip loses media playback options (#74)" as a beta
blocker: "a deck opened and saved silently loses show behaviour". Not any more.
A test now sets every option PowerPoint's Playback tab offers on a video —
start automatically, loop until stopped, rewind when done, volume, play across
slides, hide while not playing, play full screen, trim start and end, fade in
and out — saves the deck, opens it again and compares. All of them come back.
The test reports every option that fails in one run rather than stopping at the
first, so a regression names what it broke.

One thing learned by trying to make the test fail, which is the only way to
know a test does anything. The first attempt broke `media_clip_to` in
`convert.rs`, which maps our `MediaClip` onto craft's, and **the test still
passed**. Those options do not travel through that struct at all. They are
written and read by this crate's own timing-tree code — `lib.rs:732` decides
whether a clip needs a timing node, `lib.rs:806` writes `repeatCount` and the
`fill` that carries rewind, and `lib.rs:306` reads them back. Breaking
`if clip.loop_play` there fails the test with the words it was given.

Worth knowing before trusting a drift test: a line that looks like the one
under test is not the same as the line under test. Both files are byte-for-byte
as they were.

### A sixth false reading, for completeness

Checking the narrow-screen fix above, the browser kept showing the old layout
after three rebuilds. The stylesheet it had loaded was a cached copy from
before the edit — `curl` got the new one from the same server, and the page's
own `document.styleSheets` had no trace of the new rule. A cache-busting query
on the page's URL does not refresh a stylesheet it links to.

The screenshot looked exactly like a change that did not work. The rule was
confirmed by injecting it into the live page and watching the list stack, then
left in the source where it belongs. Sixth tonight, same shape as the others:
the way the answer arrived was broken, not the answer.

## The presenter window forgot which display it was put on

The checklist has presenter view as Partial, and checking it found notes,
a pausable timer and a next-slide preview all present, in a window of their
own. What was missing is smaller than "a second display" and more annoying:
the window did not remember where it had been put.

The application already counts displays. `app/playback.rs:13` opens presenter
view only when there are two or more, which is what PowerPoint does and for a
good reason given in the comment: on one display the two windows cover each
other, and the compositor stops pacing whichever ends up behind. The window
is also built with `opens_over_full_screen`, so it stands beside a full-screen
show rather than becoming a layer over it.

What it lacked was a save key. The shell keeps a window's place and size
across runs under one, and caps a saved place to the work area of a monitor
that still exists, so unplugging the second display cannot open it off the
edge of the first. The second document window has used this since before the
fork; the presenter window now uses it too, under
`oryn_deck_ui_egui.presenter_view`.

**Not verified on two displays.** This machine has one, and the control
channel cannot move an operating-system window, so what was checked is that it
compiles, that the eighteen presenter tests pass, and that it is the same call
the second document window already makes. The row stays Partial: nothing yet
*puts* the window on the other display by itself, which is what would finish
it.

## There were fourteen inherited documents, not eleven

Twice tonight the number of documents that came with the code was written
down, and twice it was wrong. `AGENTS.md` said eleven and about 180 issue
references; `docs/inherited-documents.md` said twelve and gave per-file counts
whose measure was never stated and which no longer reproduced.

Three tests in `xtask/src/inherited.rs` now hold the three claims:

- every document the list names carries the inherited banner, because a reader
  who opens one directly never sees the list;
- every document carrying the banner is in the list, because forking a second
  application brings more of them;
- every count in the table is what the stated command produces, and `AGENTS.md`
  quotes the same total.

The second test failed the first time it ran, and again after the fix: it
found `egui-037-migration-plan.md`, then `nightly-release-preparation.md`, both
of them in the import commit, both banner-carrying, neither listed. Fourteen
documents, 447 references.

The lesson is narrow and worth keeping: a count in a document is a claim like
any other, and the ones nobody can rerun are the ones that drift. Every number
in that table now has the command that produces it printed underneath.

## Which parts of the gap list to trust

Thirteen of `docs/gaps.md`'s sections were checked against the code tonight.
The result divides cleanly, and the division is more useful than any single
finding.

| Section | Verdict |
|---|---|
| Close discards an edited presentation without asking | **Stale** — fixed before the fork, now tested |
| Macro-enabled variants aren't recognized | **Wrong** — they open; saving dropped the macros, which now warns |
| Round trip loses media playback options | **Stale** — every option survives, now tested |
| No printing | **Stale** — a 392-line pane; only the outline layout was missing, and it is here now |
| Notes and Handout masters | **Stale** — landed after the scoring |
| SmartArt editing is shallow | **Understated** — 16 commands, 28 layouts, 2,377 lines |
| Image paste fails on Windows | **Does not reproduce** — tested on Windows 11 |
| Font weights beyond Regular, Bold and Italic | **Half right** — the stated reason is wrong; SemiBold resolves |
| SVG pictures don't render | **Correct** — and the insert now says so |
| PDF export rasterizes slide artwork | **Correct** |
| Copying text and cell ranges | **Correct** — `edit.rs:105` copies cells as tab-separated text, exactly as described |
| Edit points, text warp, 3-D | **Correct** — and precise about what is approximate |
| Proofing: spelling, thesaurus, AutoCorrect | **Correct** — no such command exists |

The pattern: where a section describes something **partially** done, it is
accurate and often precise to the percent — the Edit points entry names which
segment operations exist and that arc placement differs by one to three per
cent of path length, and the code matches. Where a section says a feature is
**absent**, it is as likely as not to be out of date, because the thing it
describes was built afterwards and nobody came back to the sentence.

So: trust the detail, check the absences. That is also the cheaper half to
check — four of the five stale entries above were settled by reading a file,
not by running anything.

## Messages the engine builds now go through the catalog

The rule here is that user-facing text goes through the translation system with
the English as its key. Text the engine builds was not: the engine has no
catalog, and the window showed what it was handed, verbatim, in every language.
Both notices added tonight — the one about a deck's macros and the one about an
SVG that will not be drawn — would have been English for everyone.

`tl!` is a runtime lookup over a `&str`, so the fix is to look the text up where
it is shown rather than where it is built: `UiRequest::Message` and a command
result's `note` both pass through `i18n::t` now. A message with a number or a
file name interpolated into it matches no key and comes back unchanged, which is
the right answer for one.

Tested with a fixture catalog holding a German translation of the SVG notice:
inserting an SVG with the interface in German shows the German, and does not
show the English. Removing the lookup fails it.

This does not make the strings translated — nobody has translated them — it
makes them translatable, which is what the rule asks for.

## There is no release workflow, and the packaging scripts treat fonts as optional

`AGENTS.md` says releases must set both `CRAFT_FONTS_DIR` and
`CRAFT_FONTS_REQUIRED` or they ship fontless. Checking what that rule applies
to: `.github/workflows/` holds one file, `ci.yml`. There is no release
workflow. The packaging scripts refer to "the release workflow" as though
there were, and `packaging/macos/nightly.sh` lists `CRAFT_FONTS_DIR` among its
optional inputs.

So nothing is shipped yet, and the rule has nothing to be violated by. What
exists is the shape of the trap: `copy_font_licences` returned quietly when the
variable was unset, and a package built that way has no embedded faces, carries
no font licences, and looks finished. It is only on a machine with no system
font for the script in the document that anybody finds out.

It now says so on standard error. Run both ways here: without the variable it
prints the line, with it set to a craft-fonts checkout it copies 39 OFL files.
That is the last place it can be said before the package exists.

Writing the release workflow is the owner's, and the rule should be enforced
there — a release build with `CRAFT_FONTS_REQUIRED` unset should not start, not
merely complain.

### Watching it in a real window changed the design twice

The notice was written against the window-harness test, which passed. Running
the application and inserting an SVG over the control channel found two things
the test could not.

**A notice card did not appear.** The harness shows one; a running window,
started detached with `--control`, showed none — not for this note, and not for
an open that failed, whose message reached the status line in the same session.
Whether notices are invisible only in a detached, unfocused window or more
generally is not established here, and it is older than anything changed
tonight: the missing-fonts notice goes the same way. The note was moved to the
status line, which was watched working, rather than left on a channel that
could not be seen.

**Then the status line truncated it.** 124 characters became
"…and saved whole, but on…", cutting off the half that says what will be on the
slide. Rewritten to 75 characters, it reads in full:
"SVG isn't drawn yet: the picture is kept and saved, shown as a placeholder."

Both were found by looking at a screenshot of the running program. Neither
would have failed a test, because a test that asserts the text is somewhere
cannot see that it is cut in half.

### The macro warning was truncated too

Having found the status line truncates, the obvious next question was what else
goes to it. The macro warning did: a real `.pptm`, built by exporting the
sample deck and rewriting its content types, opened with

    This presentation contains macros. Oryn Deck doesn't run them, and they
    are left out of anything it saves.

and the window showed "…and they are left out of an…". It is now
"This deck has macros: they aren't run, and saving leaves them out.", 66
characters, which reads in full.

**The working limit is about 84 characters** on this window at this size. The
status line is the only place a one-off message appears, so anything written
for it should be shorter than that, and should be looked at in a window before
it is called done.

### Then the same question, asked of everything else on that line

Two truncated messages in a row is a pattern, so the rest were swept. No string
literal handed straight to `set_status` or `notify` is over 84 characters. Three
sentences in the engine were, and two of them were the same one repeated:

- The password-protected message, 88 characters before a file name was put in
  front of it, so always over. Now "…is password-protected, and Oryn Deck can't
  open those yet.", and the `ppt` crate's existing test asserts the length.
- The repaired-copy report, which is **composed**: a line per lost picture, per
  lost slide, per warning, per note, and then the instruction to save under a
  new name. It has no bound, so for a badly damaged file the one sentence
  telling the reader what to do was always the part that got cut. The
  instruction now comes first and the detail follows it. A test builds a
  damaged file whose report overflows and asserts the instruction is inside
  the first 84 characters; putting it back at the end fails that test with
  "truncation cut the instruction off".

The general rule, now written where the code is: **what the reader must do goes
first, and the detail after it.** A composed message cannot be kept short, so
it has to degrade in the right order.

### Two more rows, and the same split as before

Checked with the time left, both from the "missing" half of the gap list:

- **Equations.** Kept and round-tripped — `RunKind::Math { omml }` holds the OMML
  as XML, and `pptx/tests/it/math_ns.rs` covers the awkward case where the math
  namespace is declared on the slide root or on a wrapper rather than on the
  equation. Not authorable: no `insert.equation` command exists, and
  `dialogs/equation.rs` is a 41-line prettifier, not an editor. The row said
  "checklist row missing", which reads as "nothing is there".
- **Laser pointer.** The laser exists: a show command labelled "Laser" on Cmd+L,
  with a test asserting it changes what a drag means. The row's claim is narrower
  than it looks — "from the presenter window" — and `show/presenter.rs` does not
  mention it, so that part stands.
- **OpenDocument `.odp`.** Genuinely absent. The only mentions are two doc
  comments saying Oryn Deck does not write it.

That is now fifteen rows checked, and the split from the audit holds: a row
describing partial work is accurate; a row claiming absence is right about
half the time, and when it is wrong it is usually because authoring is missing
while reading and round-tripping are not.

### `app.print` told automation the deck was printed

Found by running `app.print` in the window and reading what came back:
`{"printed": true}`, while the status line said, correctly, "Opened the
presentation as a PDF to print". Oryn Deck does not drive a printer. On the
desktop it writes the print PDF to a private temporary file and opens the
system's PDF viewer; in the browser it exports a PDF. Either way the person
prints from somewhere else.

`AGENTS.md` says never to present partial behaviour as success "in the GUI and
in CLI/automation results". The GUI half was honest and the automation half was
not. It now answers

    {"openedToPrint": true,
     "how": "the print PDF was handed to the system's PDF viewer; print it from there"}

and a test asserts there is no `printed` key, so the claim cannot come back.

The print pane itself is real, as recorded earlier: `app.print` is the direct
path that skips it.

### GitHub CI has not run since 04:08; the account's Actions limit is reached

Every job of every run since `182de3fc` fails in two to four seconds with no
runner assigned and no steps recorded. That is not a code failure — nothing
compiles in two seconds. The account's Actions usage for the period:

| SKU | Minutes |
|---|---|
| Linux | 24,749 |
| Windows | 3,230 |
| macOS 3-core | 2,426 |
| Windows ARM | 31 |

$336.43 gross, $81.79 billed after the included allowance. The runs stop
because the spending limit is reached, not because the tree is broken.

**The local gate is the same gate** — `cargo xtask ci` runs all nine steps, and
it passed before every commit tonight. What local running does **not** cover is
the per-OS matrix: the macOS and Linux builds are unverified since 04:08.

This needs an owner decision and is not something to fix by editing the
workflow: `ROADMAP.md` records "every push runs a full CI matrix that nothing
supersedes" as a deliberate choice, and narrowing it trades coverage for money.
The options are to raise the spending limit, to make the repository public
(public repositories do not consume minutes — but that is one of the actions
`AGENTS.md` says to ask about first), or to cut the matrix.

### The release pipeline is eight missing files, not one

Earlier tonight this was recorded as "there is no release workflow". A guard in
`xtask` that checks every workflow the packaging scripts read now says the real
number:

    extra.yml, nightly-dispatch.yml, nightly-release.yml, nightly-sign.yml,
    nightly-unsigned.yml, nightly.yml, packaging-lint.yml, release.yml

`.github/workflows/` holds `ci.yml` and nothing else. The import deleted
upstream's workflows, correctly — they called a shared actions repository that
carries no licence — and kept the packaging code that drives them.

So `packaging/nightly-release-tests.py` opens `.github/workflows/nightly.yml`
on its first line of real work and dies on `FileNotFoundError`. It has never
run. `cargo xtask scripts` parses it and passes, because parsing and running
are not the same claim — the same shape of mistake as the rest of the night.

`xtask/src/workflows.rs` pins the list. A ninth dangling reference fails the
test, and so does writing one of the eight without striking it off. That
records the gap; it does not approve it. Releases still cannot be built by CI,
and when they can, `CRAFT_FONTS_DIR` and `CRAFT_FONTS_REQUIRED` must both be
set or they ship with no fonts.

### Saved deck carried the OS that saved it

First real cross-platform CI run since 04:08 → one job red: `xtask ci` on
Linux. `format::golden_tests::a_save_writes_the_golden_package_bytes`:

    deck.oryndeck changed (6334 bytes, golden has 6334)

Same length, different bytes. Cause: ZIP central dir records "version made
by", high byte = system. `zip` crate fills from `cfg!(windows)` → 0 (MS-DOS) on
Windows, 3 (Unix) elsewhere. 7 entries → 7 bytes differ, length identical.
Golden was written on Windows, so it passed here and nowhere else.

Not a test fault. Real defect: same deck, two machines, two files. Nothing
downstream can compare, sign, cache or de-dup bytes that move with the
writer's OS, and the field says nothing true either — the unix permissions
beside it are written the same on every platform. `craft-zip`'s own doc
comment claims "the output is deterministic".

`craft-zip` is a pinned upstream dep, protected, so the fix is ours:
`oryn_deck_container::write` now walks the directory it just wrote and stamps
every "version made by" system byte 0, incl. the ZIP64 end record's copy.
Golden bytes unchanged — 0 is what Windows already wrote.

**The shape again, in a new place:** test existed, asserted the right thing,
and had never run where it could fail. Nine instances tonight were a check
that passes without checking. This one is a check that only ever ran on the
platform it agreed with. Platform coverage is part of whether a check ran.

Wider, unfixed: no other member of the package is proven platform-independent
— only these bytes, and only because one test compares them. Each forked app
gets its own golden set; each should be blessed once and then compared on
every target, not on whichever machine blessed it.

### Interface tests needed a GPU the runner does not have

Golden bytes fixed → next Linux-only failure surfaced. 5 `ui-egui` tests:

    Failed to create render state: CustomNativeAdapterSelectionError("No adapter found")

`egui_kittest` asks wgpu for an adapter and **prefers a CPU one** (its own
comment names lavapipe). GitHub runner: no GPU, no Vulkan ICD → zero adapters.
Missing test input, same class as `CRAFT_FONTS_DIR`, not a code fault — tests
pass on a desktop. CI now installs `mesa-vulkan-drivers` (lavapipe) plus
`libgl1-mesa-dri`/`libegl1` for a software GL path behind it.

**Why it took two CI runs:** `cargo test` stops at the first failing test
binary. The format golden failure hid these five for a full 10-minute cycle.
`cargo xtask ci` now passes `--no-fail-fast`, so the gate says everything it
already knows in one run.

Both nights' lesson restated: a gate that stops early reports less than it
knows, and a test that runs on one platform has been checked on one platform.
