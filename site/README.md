# The orynapps.com site

A static site with no build dependencies. `node site/build.mjs` reads
`site/data/apps.js` and writes 32 pages into `site/dist`, along with
`_headers`, `_redirects`, `sitemap.xml` and `robots.txt`.

```
node site/build.mjs
python3 -m http.server 8791 --directory site/dist
```

`site/dist` is generated and is not committed.

## Where the numbers come from

The ledger's parity figures live in `site/data/apps.js`, and two tests in the
gate keep them honest. One checks that the figure published for Oryn Deck is
the percentage `cargo xtask parity` computes from `docs/parity-checklist.md`,
so a recomputation cannot leave the published number behind. The other refuses
any non-zero figure for an application that has no checklist computing it,
which is the rule in AGENTS.md — never hand-edit a parity number up — made
checkable.

A page that overstates what the software does is the one failure this project
cannot afford, so the number on it is the one the measurement produced.

## Deploying

The site is ready to deploy and has not been deployed. Two things have to
happen first, and both belong to the owner rather than to a build step:

1. **The `oryn-apps` GitHub organisation does not exist.** It can only be
   created through the web interface, not the API. Every "Source" link on the
   site points at `github.com/oryn-apps/oryn` (override with the
   `ORYN_REPO_URL` environment variable), so until that organisation
   exists and the repository is moved there, those links lead nowhere.
2. **The repository is private.** Publishing a site that invites people to
   read the source, next to a repository they cannot open, is worse than
   publishing nothing. Making it public is irreversible in practice: it can be
   cloned and indexed within minutes.

Once both are done:

```
node site/build.mjs
npx wrangler pages deploy site/dist --project-name oryn
```

The domain is registered on Cloudflare, so Pages is the shortest path. Nothing
on the site needs a server: it is HTML, one stylesheet and one SVG.

The command says `wrangler` on purpose. Cloudflare's `cf` CLI became generally
available on 2026-12-09 and replaces wrangler for most things, but it has no
Pages equivalent, so this deploy still goes through wrangler.
