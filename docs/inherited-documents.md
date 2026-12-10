# Documents that came with the code

Twelve documents in `docs/` were written by the team that published the
application this was forked from. They arrived in the import commit and
describe the same code we now have, which is why they are kept. What they
carry alongside the description is not ours, and reading them as though it were
leads people wrong.

| Document | `#NNN` references |
|---|---|
| `ui-parity.md` | 42 |
| `gaps.md` | 37 |
| `target-app-parity.md` | 35 |
| `file-format-parity.md` | 27 |
| `slideshow-parity.md` | 23 |
| `roadmap.md` (lower case; `ROADMAP.md` at the root is ours) | 21 |
| `localization-parity.md` | 14 |
| `parity-checklist.md` | 11 |
| `animation-parity.md` | 11 |
| `architecture.md`, `module-split-map.md`, `mcp.md` | 5 between them |

## Three things in them are theirs

**The issue numbers.** Around 180 of them, written bare, some four digits.
GitHub resolves a bare `#60` against the repository it is rendered in, so here
they point at this project's own issues — which start at 1, of which the first
two are dependency updates. Every `#NNN` in these files is a pointer into the
original project's tracker, which this project cannot read, close or renumber.

**The dates and the review cadence.** "Last reviewed" lines, change logs and
revision histories record their review process. `gaps.md` carries two such
lines because the import left them duplicated. None of them says anything about
when Oryn last looked.

**The estimates and the scores.** Hour estimates come from their calibration
against their own agent runs. The parity scores in `parity-checklist.md` were
taken by them against PowerPoint for Mac 16.113 in October 2026; this project
recomputes the summary from the rows and fails the build when the two disagree,
which makes the published figure *consistent*, not *verified*. The site's
parity page says so.

## Why they are kept

They describe this code. Deleting them throws away an accurate account of where
the application falls short, and rewriting them would mean inventing review
dates and scores nobody here took. The honest arrangement is to keep them,
label them, and replace each part as the work reaches it: a row gets re-scored
when the feature behind it is touched, an entry gets re-reviewed when someone
works on it.

Two inherited documents are handled differently and are listed in the rebrand
manifest's `ours`: the egui migration plan and the nightly release preparation
record describe *their* repositories rather than this code, so they keep the
real upstream names in their links.
