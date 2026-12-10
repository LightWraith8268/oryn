<h1 align="center">Oryn</h1>

<p align="center">
  <b>Creative and productivity software you own. Open source, installed on your machine, and impossible for anyone to switch off.</b>
</p>

<p align="center">
  <a href="https://orynapps.com">orynapps.com</a> ·
  <a href="https://orynapps.com/apps/">Every application</a> ·
  <a href="https://orynapps.com/parity/">How parity is measured</a>
</p>

---

Microsoft discontinued Publisher in October 2026 and retired Access web
databases in 2018. Adobe rents you Photoshop by the month. Oryn is the other
arrangement: twenty-five applications and a self-hosted server, under the GPL,
that read and write the file formats you already have.

**This is early.** Nothing is at parity with anything yet, and the ledger on
the website says so, including the zeros. Oryn Deck is going through the import
pipeline first.

## What is here today

| | |
|---|---|
| `deck/apps/` | Oryn Deck: desktop, CLI and web builds of the presentation application |
| `deck/crates/` | The engine, split into layers — geometry, colour, model, text, render, formats, PDF, engine, UI |
| `tools/oryn-rebrand/` | The pipeline that imports an upstream application and rebrands it, with the gates that keep the result honest |
| `manifests/` | One rebrand manifest per application: the one that was imported, and the one prepared next |
| `site/` | The orynapps.com static site, generated from the same ledger the repository uses |
| `docs/upstream.md` | Where the code came from, which upstream repositories are usable, and why |

## Building

A Rust toolchain is all you need.

```
git clone https://github.com/oryn-apps/oryn
cd oryn
cargo build --release
```

Run the presentation application with a sample document:

```
cargo run --release -p oryn-deck -- --sample
```

Headless, for scripting:

```
cargo run --release -p oryn-deck-cli -- render --sample --all --scale 1 out/
```

Browser builds use [Trunk](https://trunkrs.dev): `cargo install trunk`, then
`cargo xtask wasm`.

`cargo xtask ci` runs everything CI runs: formatting, clippy, tests, the
layering check and the WebAssembly build.

## Three ways to run the same application

Not three products — one codebase, compiled for wherever you need it. Each
application installs and runs **on its own**, with no launcher, no account and
no server. The **launcher** is optional and shares fonts, themes and extensions
between applications. The **browser build** is the same engine compiled to
WebAssembly, not a reduced imitation of the desktop version.

Oryn Hub, the self-hosted server, is never required to use an application.

## Licence

Applications and libraries are **GPL-3.0-or-later**. Oryn Hub is
**AGPL-3.0-or-later**, because a network service under a plain GPL could be run
as a modified product with nothing published. See [`LICENSE-GPL`](LICENSE-GPL)
and [`LICENSE-AGPL`](LICENSE-AGPL).

## Credits, and what this is a fork of

Most Oryn applications are forks of the ArtCraft *Craft* applications,
published by the ArtCraft Team under MIT OR Apache-2.0. That genuinely
permissive licence is the reason this project could begin at all rather than
spending years reaching a starting line, and it deserves saying plainly.

Those licences, the upstream `NOTICE` and every third-party attribution are
kept in this repository unchanged, and the build refuses to publish if any of
them goes missing. As Apache-2.0 requires, the files have been modified:
product names, identifiers, file extensions, icons and user-visible text are
replaced, the brand assets are removed, and the combined work is relicensed as
above. [`NOTICE.oryn`](NOTICE.oryn) enumerates the changes.

Because Oryn is GPL and upstream is permissive, upstream cannot take
improvements back from this fork. That door was closed knowingly.

"ArtCraft", the ArtCraft names, wordmarks, logos and mascot characters are
trademarks of the ArtCraft Team. They are not licensed to this project and are
not used by it; no affiliation or endorsement is claimed. Every brand asset was
deleted on import, and a check in continuous integration fails the build if a
single reference survives.

Product names such as Photoshop, Illustrator, Excel and SharePoint belong to
Adobe and Microsoft respectively, and appear only to say what each application
is for.

Copyright 2026 Multi-Class Holdings LLC.
