# Documents that came with the code

Fourteen documents in `docs/` were written by the team that published the
application this was forked from. They arrived in the import commit and
describe the same code we now have, which is why they are kept. What they
carry alongside the description is not ours, and reading them as though it were
leads people wrong.

| Document | `#NNN` references |
|---|---|
| `target-app-parity.md` | 92 |
| `gaps.md` | 82 |
| `egui-037-migration-plan.md` | 55 |
| `ui-parity.md` | 50 |
| `roadmap.md` (lower case; `ROADMAP.md` at the root is ours) | 41 |
| `file-format-parity.md` | 33 |
| `slideshow-parity.md` | 30 |
| `localization-parity.md` | 21 |
| `animation-parity.md` | 13 |
| `nightly-release-preparation.md` | 12 |
| `parity-checklist.md` | 12 |
| `architecture.md` | 3 |
| `module-split-map.md` | 2 |
| `mcp.md` | 1 |

Counted today, as occurrences rather than distinct numbers, by
`grep -o "#[0-9]\+" docs/<file> | wc -l`. The figure moves when one of these
files is edited, including by the banners above, a few of which quote an issue
number while saying not to follow it. Run the command rather than trusting the
number: an earlier version of this table gave counts whose measure was never
written down, and they could not be reproduced.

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
