# Upstream

Oryn is a hard fork. Upstream remotes are kept read-only, for mining features
and fixes, never for merging.

| Remote | URL | Imported at |
|---|---|---|
| `upstream-deckcraft` | https://github.com/storytold/deckcraft | `a198beff6d156595e8757d8276d3ef161e54f19a` |

Pinned upstream libraries (consumed, not forked into this tree):

| Crate source | Revision |
|---|---|
| `storytold/craft-libs` | `82ae5969349f2f70175011e01983eea32e4ae905` |
| `storytold/craft-i18n` | `bfed1eb8df6f6fa9afe6e1c6b4683e110fd9560d` |

## Why `crates/<name>` paths never move

The rebrand renames crate *names* and all product-facing identity, but never
the `crates/<name>` directory paths. That is deliberate: it keeps

    git log -p upstream-deckcraft/main -- crates/model

useful for years. Mining value decays as the code diverges functionally, which
is accepted; throwing it away on day one for no gain is not.

`apps/deckcraft*` are the exception — those paths carry an upstream product
name, so they move to `apps/oryn-deck*`.

## Licensing

Upstream is MIT OR Apache-2.0. Those licenses, the upstream `NOTICE` and
`ATTRIBUTION.md`, and every third-party notice are retained verbatim; the
rebrand tool treats them as immutable. The combined work is GPL-3.0-or-later
(AGPL-3.0-or-later for Hub). See `NOTICE.oryn`.
