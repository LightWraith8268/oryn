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

The ledger's parity column comes from each application's own checklist, the
same file `cargo xtask parity` computes. Nothing on the site is typed in by
hand, and the CI job refuses a build whose ledger claims a high score for an
application with no harness behind it. A page that overstates what the
software does is the one failure this project cannot afford.

## Deploying

The site is ready to deploy and has not been deployed. Two things have to
happen first, and both belong to the owner rather than to a build step:

1. **The `oryn-apps` GitHub organisation does not exist.** It can only be
   created through the web interface, not the API. Every "Source" link on the
   site points at `github.com/oryn-apps/oryn`, so until that organisation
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
