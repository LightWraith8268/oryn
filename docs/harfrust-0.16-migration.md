# Bumping harfrust 0.13 → 0.16 (Dependabot PR #2)

Dependabot's group bump carries twelve ordinary version bumps and one API break.
`harfrust` 0.13.3 → 0.16.2 removes four types the font crate is built on. The bump
cannot be taken without this migration, and the other twelve cannot be taken
separately while they share one PR.

## What the build says

Bumping the version alone fails with `E0432`/`E0433`/`E0425` on:

| Gone in 0.16 | Where we use it |
|---|---|
| `harfrust::UnicodeBuffer` | `fonts/src/shape.rs:10`, and twice in the shaping loop |
| `harfrust::FontRef` | `fonts/src/fontdb.rs:294`, `:760` |
| `harfrust::ShaperData` | `fonts/src/fontdb.rs:211` (a `FontFace` field), `:761` |
| `harfrust::ShaperInstance` | `fonts/src/fontdb.rs:216` (a `FontFace` field), `:763` |

## What replaces them

Read from the 0.16.2 sources in the registry, not from release notes.

- **`UnicodeBuffer` → `Buffer`.** `Buffer::new()`, `set_pre_context`, `set_post_context`
  and `guess_segment_properties` keep their names. `buf.add(ch, cluster)` becomes
  `buf.push(codepoint, cluster)`. `set_script` and `set_language` now take `Option<_>`,
  so the two `if let Some(s)` arms pass `Some(s)` instead of `s`.
- **`FontRef` → `read_fonts::model::Font`**, re-exported as `harfrust::Font`. It has **no
  lifetime parameter** — it owns or shares its source — which is what makes this
  migration tractable: `FontFace` can hold a `Font` by value.
- **`ShaperData` + `ShaperInstance` → `ShaperFont<'a, 'f>`**, built with
  `ShaperFont::new(&font)`. It borrows the `Font`, so it is built per shaping call rather
  than stored. Variations are no longer a separate instance object: they are set on the
  `Font` through `InstanceBuilder::variations(...)`, and the shaper reads
  `font.normalized_coords()`.
- **Shaping is a free function.** `shaper.shape(buf, options) -> GlyphBuffer` becomes
  `harfrust::shape(&shaper_font, &mut buffer, options) -> Result<(), ShapeError>`, and the
  glyphs are read back off the same buffer with `glyph_infos()` and `glyph_positions()`.

## The shape of the change

1. `FontFace`: `pub shaper: harfrust::ShaperData` and `pub instance: Option<ShaperInstance>`
   become one `pub font: harfrust::Font`. Two fields out, one in.
2. `fontdb.rs:760-763`: build the `Font` once, with the variation settings already applied
   through the instance builder, instead of a `ShaperData` plus a conditional
   `ShaperInstance`.
3. `shape.rs:58`: `face.shaper.shaper(&hb).instance(...).build()` becomes
   `ShaperFont::new(&face.font)`.
4. `shape.rs:61-89`: `UnicodeBuffer` → `Buffer`, `add` → `push`, two `Option` wraps, and
   the result read off the buffer rather than returned.

Everything else in the group bump is a version number.

## Why it is not done here

The error path and the glyph-budget check in `shape.rs` both read the returned
`GlyphBuffer`; with the result on the buffer instead, that logic needs rewriting rather
than renaming, and `fonts` is the crate two failing tests already depend on a font
directory for. It is an hour's careful work with the shaping tests in front of it, not a
rename, and it should not be done at the end of a session.

`deps/harfrust` holds the version bump and nothing else, so the next person starts at the
error list above rather than at a green build.
