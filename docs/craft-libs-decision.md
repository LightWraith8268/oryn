# What to do about craft-libs

Oryn Deck depends on craft-libs, upstream's shared library repository, pinned
at `82ae596`. It is where the inherited identity that `oryn-rebrand scan`
cannot see lives: `docs/known-issues.md` lists what reaches users. This is the
measurement behind the choice, so the choice can be made quickly.

## Size

248 crates. Fourteen of them carry upstream's identity, about 122,000 lines
between them:

| Crate | Lines | What it carries |
|---|---|---|
| `update` | 18,860 | installer directories `.artcraft-launcher-*` |
| `menu` | 20,300 | the suite's default theme |
| `font-manager` | 14,696 | launcher references |
| `automation` | 13,588 | launcher references |
| `ipc` | 12,079 | launcher references |
| `platform` | 11,685 | launcher references |
| `theme` | 11,639 | `craft.artcraft`, display name "ArtCraft" |
| `control` | 5,550 | `Documents/ArtCraft/Agents`, the agents panel's text |
| `theme-store` | 4,740 | the suite's default theme |
| `font-catalog` | 4,991 | launcher references |
| `nightly` | 1,997 | launcher references |
| `theme-editor` | 1,125 | the suite's default theme |
| **`deckcraft-format`** | **745** | **the media type in every file we save** |
| `flags` | 524 | `ArtCraft/flags.toml` |

We depend directly on five: `craft-deckcraft-format`, `craft-nightly`,
`craft-ui`, `craft-update`, `craft-mcp-server`.

## The options

**Fork the whole repository.** Complete control, and the only option that
fixes every entry in the known-issues list. It also means owning 248 crates
we did not write and cannot review, and re-doing that merge on every upstream
change. Too much to carry for the three defects it fixes.

**Fork the crates that carry identity, one at a time, by need.** Cargo's
`[patch]` can redirect a single package name, so each one is an independent
decision rather than a commitment to the rest. The format crate is the
obvious first: 745 lines, no identity-bearing dependencies, and it defines
Oryn Deck's own container. Recommended.

**Ask upstream to make the names configurable.** Cheapest if accepted, and
unlikely to be: the request comes from a fork competing with them.

**Accept it.** The names stay on our users' screens and in their Documents
folder. Already rejected: a suite cannot argue that you own your tools while
telling you to change a setting in a product you do not have.

## Why the format crate goes first

Everything Oryn Deck saves is stamped `application/vnd.storyteller.deckcraft`,
so every file a user creates claims to belong to the application we forked
away from. That is the one defect that gets worse with time rather than
staying still, because it is written into files that outlive any release.

The crate already does the thing this needs: it reads a `LEGACY_MIMETYPE`
from upstream's own earlier rename and writes only the current one. Forking it
means following the pattern that is already there — write ours, read theirs —
so documents from DeckCraft and SlideCraft keep opening.

Nothing else in the list has that property. The theme name, the agent folder
and the installer directories are all wrong in the same way tomorrow as today,
and can be fixed whenever the crate that carries them is forked for some other
reason.
