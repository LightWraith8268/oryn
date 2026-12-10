# Feature naming

Oryn Deck uses **Diagram**, **Diagram Design** and **Diagram Styles** for its diagram feature,
and **Decorative Text** / **Decorative Text Styles** for styled text. Menus, dialogs, tooltips,
command labels, errors and newly generated object names use these names.

No other company's product or feature name appears on a display surface. That covers the suite
this project reimplements and the suites the other Oryn applications are measured against.

## What changed on 2026-12-10, and why

An earlier version of this document kept a compatibility boundary: the display names changed,
but `smartArt.*`, `insert.smartArt`, `insert.wordArt`, the dialog and icon IDs and the
persisted tab key `SmartArt Design` stayed as they were, so saved state and the control channel
would not break.

The owner's rule is wider than that boundary: Oryn's names must not match ArtCraft's, or
Microsoft's, or Adobe's, or those of any other product being remade. An identifier a person can
type at the control channel is a name we publish, so the boundary was retired.

- `smartArt.*` → `diagram.*` (13 commands)
- `insert.wordArt` → `insert.decorativeText`, `shapeFormat.wordArt` → `shapeFormat.decorativeText`
- Tab key `SmartArt Design` → `Diagram Design`, and the display-label mapping it needed is gone
- Icons `smart-art` → `diagram`, `convert-smart-art` → `convert-to-diagram`
- Modules `cmd/smartart{,.rs}`, `ribbon/smartart.rs`, `panels/smartart{,_tests}.rs` → `diagram`

This breaks saved ribbon state and any script written against the old command ids. Nothing is
released yet, so nothing in the world depends on them.

## What keeps the old spelling, and why

- **Format literals.** `wordArtVert` and `wordArtVertRtl` are `ST_TextVerticalType` values that
  go into and come out of the file. `PowerPoint Document` is a stream name in the `.ppt`
  compound file; `PowerPoint.Slide.8` is an OLE class id. Changing one of these writes a file
  nothing can read.
- **Fallback text written into a `.pptx`** for another program to display.
- **Font family names**, such as `Microsoft YaHei`.
- **Document-owned object names.** A name an author typed in their own file is theirs. The
  import boundary (`pptx::convert::our_name_for`) renames only the labels the reading library
  derives from the format itself — `SmartArt`, `WordArt` — because those are its words, not the
  author's.
- **The disclaimer**, which cannot say this project is unaffiliated with a company without
  naming that company. It is matched in full so the words cannot drift into a label.
- **Comments and documentation.** The guard reads string literals. Describing what another
  program does is how a compatibility codebase explains itself, and `docs/` compares Oryn Deck
  to its counterpart by name on purpose.

## Regression coverage

`deck/crates/ui-egui/tests/display_names.rs` scans production string literals under
`ui-egui/src` and `engine/src/cmd` for the banned names, with a reason recorded for each
exception. It uses the standard library only, so it runs without a full application build.
Whole-word and case-sensitive: ordinary English words that happen to be product names
elsewhere — Word, Access, Pages, Numbers, Sketch, Canvas — are deliberately not banned.

These focused checks do not replace application or visual testing.
