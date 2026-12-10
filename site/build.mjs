// Static site generator for orynapps.com. No framework, no dependencies.
//   node site/build.mjs        -> site/dist
//
// Every page is rendered from site/data/apps.js, so the ledger on the site and
// the ledger in the repo can never drift apart.

import { mkdir, writeFile, readFile, rm, cp, readdir } from 'node:fs/promises';
import { existsSync } from 'node:fs';
import path from 'node:path';
import { APPS, GROUPS, COUNTS, parityState } from './data/apps.js';

const ROOT = path.dirname(new URL(import.meta.url).pathname.replace(/^\/([A-Za-z]:)/, '$1'));
const OUT = path.join(ROOT, 'dist');
// Every link to the source on every page. Override with ORYN_REPO_URL if the
// repository moves: `ORYN_REPO_URL=https://github.com/owner/name node site/build.mjs`.
const DEFAULT_REPO = 'https://github.com/LightWraith8268/oryn';
const REPO = process.env.ORYN_REPO_URL || DEFAULT_REPO;

// Repositories the site has pointed at that were never created. A build against one of
// these writes links that go nowhere, which is worth refusing to call deployable. The
// list is literal on purpose: "is the default" was the old test, and it went wrong the
// moment the default became a repository that exists.
const PLACEHOLDER_REPOS = ['https://github.com/oryn-apps/oryn'];
const isPlaceholderRepo = PLACEHOLDER_REPOS.includes(REPO);

/* ---------------------------------------------------------------- helpers */

const esc = (s) =>
  String(s).replace(/[&<>"']/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' })[c]);

function stage(app) {
  if (app.active) return { id: 'importing', label: 'imported, building' };
  if (app.origin === 'new') return { id: 'unwritten', label: 'not written yet' };
  return { id: 'queued', label: 'forked, not started' };
}

const NAV = [
  ['/apps/', 'Apps'],
  ['/hub/', 'Hub'],
  ['/install/', 'Install'],
  ['/parity/', 'Parity'],
  ['/licence/', 'Licence'],
];

function layout({ title, description, body, current = '', wide = false }) {
  return `<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>${esc(title)}</title>
<meta name="description" content="${esc(description)}">
<meta name="color-scheme" content="dark">
<link rel="icon" href="/oryn.svg" type="image/svg+xml">
<link rel="preload" href="/fonts/archivo-400-700-latin.woff2" as="font" type="font/woff2" crossorigin>
<link rel="stylesheet" href="/fonts.css">
<link rel="stylesheet" href="/styles.css">
</head>
<body${wide ? ' class="wide"' : ''}>
<a class="skip" href="#main">Skip to content</a>
<header class="masthead">
  <a class="wordmark" href="/" aria-label="Oryn home">
    <svg class="mark" width="22" height="22" viewBox="0 0 22 22" aria-hidden="true"><path d="M3 19 L11 3 L19 19" fill="none" stroke="currentColor" stroke-width="2"/><path d="M7 19 L11 11 L15 19" fill="none" stroke="currentColor" stroke-width="2" opacity=".45"/></svg>
    <span>Oryn</span>
  </a>
  <nav aria-label="Main">
    ${NAV.map(([href, label]) =>
      `<a href="${href}"${current === href ? ' aria-current="page"' : ''}>${label}</a>`
    ).join('\n    ')}
    <a class="out" href="${REPO}">Source</a>
  </nav>
</header>
<main id="main">
${body}
</main>
<footer class="foot">
  <div class="foot-grid">
    <div>
      <p class="foot-name">Oryn</p>
      <p>Twenty-five applications and a server, for people who would rather own their tools.</p>
    </div>
    <div>
      <p class="foot-h">Project</p>
      <a href="${REPO}">Source code</a>
      <a href="/parity/">How parity is measured</a>
      <a href="/licence/">Licence and credits</a>
    </div>
    <div>
      <p class="foot-h">Build</p>
      <a href="/install/">Install</a>
      <a href="/hub/">Run your own Hub</a>
      <a href="/apps/">Every app</a>
    </div>
  </div>
  <p class="foot-legal">
    Copyright 2026 Multi-Class Holdings LLC. Applications under GPL-3.0-or-later; Hub under AGPL-3.0-or-later.
    Derived from the ArtCraft Craft applications, MIT OR Apache-2.0, with changes made.
    ArtCraft is a trademark of the ArtCraft Team and is not used or endorsed here.
  </p>
</footer>
</body>
</html>
`;
}

function parityCell(app) {
  if (app.parity === null) {
    return `<td class="p-cell"><span class="p-na">no counterpart</span></td>`;
  }
  const filled = Math.round((app.parity / 100) * 16);
  const ticks = Array.from({ length: 16 }, (_, i) => `<i${i < filled ? ' class="on"' : ''}></i>`).join('');
  return `<td class="p-cell"><span class="bar" data-state="${parityState(app)}" aria-hidden="true">${ticks}</span><span class="p-num">${app.parity}%</span></td>`;
}

function ledgerRows(apps, { link = true } = {}) {
  return apps
    .map((app) => {
      const st = stage(app);
      const name = link ? `<a href="/apps/${app.slug}/">${esc(app.name)}</a>` : esc(app.name);
      return `<tr>
  <th scope="row">${name}</th>
  <td class="rep">${app.replaces ? esc(app.replaces) : '<span class="p-na">none</span>'}</td>
  <td class="fmt">${app.formats.slice(0, 3).map((f) => `<code>${esc(f)}</code>`).join(' ')}</td>
  <td class="stg"><span class="dot" data-stage="${st.id}"></span>${st.label}</td>
  ${parityCell(app)}
</tr>`;
    })
    .join('\n');
}

const LEDGER_HEAD = `<thead><tr>
  <th scope="col">Application</th>
  <th scope="col">Replaces</th>
  <th scope="col">Reads and writes</th>
  <th scope="col">Status</th>
  <th scope="col">Measured parity</th>
</tr></thead>`;

/* ------------------------------------------------------------------- home */

// The two facts in the opening line, checked 2026-12-10 so the page's own claim
// to be accurate holds. Publisher: "Microsoft Publisher will no longer be
// supported after October 2026" — support.microsoft.com/en-us/publisher.
// Access: creating web apps and web databases stopped in June 2017 and the
// remaining ones were shut down by April 2018 — "Access Services in SharePoint
// Roadmap", support.microsoft.com/en-us/access/access-services-in-sharepoint-roadmap.
// The line says "Access web databases", not Access: the desktop application is
// still sold, and the distinction is the difference between true and false here.
function home() {
  const body = `
<section class="hero">
  <h1>Twenty-five applications that open your files and never expire.</h1>
  <p class="lede">
    Microsoft discontinued Publisher in October 2026 and retired Access web databases in 2018.
    Adobe rents you Photoshop by the month. Oryn is the other arrangement: open source,
    installed on your machine, and impossible for anyone to switch off.
  </p>
  <div class="hero-acts">
    <a class="btn" href="/install/">Install</a>
    <a class="btn ghost" href="${REPO}">Read the code</a>
  </div>
</section>

<section class="ledger-wrap" aria-labelledby="ledger-h">
  <div class="sec-head">
    <h2 id="ledger-h">The ledger</h2>
    <p>Every application, the one it replaces, and how far along it actually is.
    Nothing here is rounded up.</p>
  </div>
  <div class="table-scroll" tabindex="0" role="region" aria-label="The ledger, scrollable">
    <table class="ledger">
      ${LEDGER_HEAD}
      <tbody>
${ledgerRows(APPS)}
      </tbody>
    </table>
  </div>
  <p class="ledger-foot">
    ${COUNTS.atParity} of ${COUNTS.total} applications at parity, and Hub is not written yet.
    ${COUNTS.forked} are forked from an existing open-source codebase; ${COUNTS.fresh} had no
    starting point. The numbers are recomputed in continuous integration from each
    application's own feature checklist, so this page is only as honest as the build is.
  </p>
</section>

<section class="band">
  <div class="sec-head">
    <h2>Three ways to run the same application</h2>
    <p>Not three products. One codebase, compiled for wherever you need it.</p>
  </div>
  <div class="trio">
    <div>
      <h3>On its own</h3>
      <p>Install a single application and use it. No suite to adopt, no launcher, no account,
      no server. Deleting everything else changes nothing.</p>
    </div>
    <div>
      <h3>As a suite</h3>
      <p>The launcher installs and updates applications and shares fonts, themes and extensions
      between them. It is optional, and every application runs without it.</p>
    </div>
    <div>
      <h3>In a browser</h3>
      <p>The same engine compiled to WebAssembly, not a cut-down imitation of the desktop
      version. Works from any static host.</p>
    </div>
  </div>
</section>

<section class="band alt">
  <div class="sec-head">
    <h2>Your files stay yours</h2>
    <p>The hard part of replacing established software is not the editing. It is reading
    and writing the formats everyone else already uses.</p>
  </div>
  <div class="pair">
    <div>
      <h3>Round trips, not imports</h3>
      <p>Open a <code>.psd</code>, save it, open it again, and get your document back.
      The test is not that the file loads: it is that nothing disappears quietly. Anything an
      application cannot represent is reported to you, by name, instead of being dropped.</p>
    </div>
    <div>
      <h3>Nothing phones home</h3>
      <p>No telemetry, in any application, ever. Generative features run models you supply,
      with your key or on your own hardware. There is no model to resell you.</p>
    </div>
  </div>
</section>

<section class="cta">
  <h2>It is early, and the ledger says so.</h2>
  <p>Oryn Deck is going through the import pipeline first, because it proves the two hard
  parts at once: a real round-trip format and a working browser build. The rest follow it.</p>
  <a class="btn" href="/parity/">What &ldquo;at parity&rdquo; has to mean</a>
</section>
`;
  return layout({
    title: 'Oryn — creative and productivity software you own',
    description:
      'Twenty-five open-source applications and a self-hosted server. Reads and writes the formats you already have. GPL. No subscription, no telemetry, no discontinuation.',
    body,
    wide: true,
  });
}

/* ------------------------------------------------------------------- apps */

function appsIndex() {
  const groups = GROUPS.map((g) => {
    const apps = APPS.filter((a) => a.group === g.id);
    if (!apps.length) return '';
    return `
<section class="grp" aria-labelledby="g-${g.id}">
  <div class="grp-head">
    <h2 id="g-${g.id}">${esc(g.name)}</h2>
    <p>${esc(g.blurb)}</p>
  </div>
  <div class="table-scroll" tabindex="0" role="region" aria-label="${esc(g.name)}, scrollable">
    <table class="ledger">
      ${LEDGER_HEAD}
      <tbody>
${ledgerRows(apps)}
      </tbody>
    </table>
  </div>
</section>`;
  }).join('\n');

  return layout({
    title: 'Every Oryn application',
    description:
      'All twenty-five Oryn applications grouped by what they are for, with the software each one replaces and the file formats it handles.',
    current: '/apps/',
    wide: true,
    body: `
<section class="page-head">
  <h1>Every application</h1>
  <p class="lede">Grouped by the work, not by the company that used to sell it to you.
  ${COUNTS.forked} are forked from an existing open-source codebase; ${COUNTS.fresh} had no
  starting point and are written from nothing.</p>
</section>
${groups}
`,
  });
}

function appPage(app) {
  const st = stage(app);
  const group = GROUPS.find((g) => g.id === app.group);
  const others = APPS.filter((a) => a.group === app.group && a.slug !== app.slug);

  return layout({
    title: `${app.name} — Oryn`,
    description: app.summary,
    current: '/apps/',
    body: `
<nav class="crumb" aria-label="Breadcrumb"><a href="/apps/">Every application</a> <span>/</span> ${esc(app.name)}</nav>
<article class="app">
  <header class="app-head">
    <h1>${esc(app.name)}</h1>
    <p class="lede">${esc(app.summary)}</p>
    <dl class="facts">
      <div><dt>Replaces</dt><dd>${app.replaces ? esc(app.replaces) : 'Nothing — it has no counterpart'}</dd></div>
      <div><dt>Status</dt><dd><span class="dot" data-stage="${st.id}"></span>${st.label}</dd></div>
      <div><dt>Measured parity</dt><dd>${app.parity === null ? 'Not applicable' : app.parity + '%'}</dd></div>
      <div><dt>Origin</dt><dd>${app.origin === 'forked' ? 'Forked from an open-source codebase' : 'Written for Oryn'}</dd></div>
    </dl>
  </header>

  ${app.formats.length ? `<section class="app-sec">
    <h2>Formats</h2>
    <p class="formats">${app.formats.map((f) => `<code>${esc(f)}</code>`).join(' ')}</p>
    ${app.formatNote ? `<p class="caveat">${esc(app.formatNote)}</p>` : ''}
    <p>Round trips are gated on losing nothing silently: open, save, reopen, and any feature
    the application cannot represent is reported by name rather than discarded.</p>
  </section>` : ''}

  ${app.note ? `<section class="app-sec"><h2>Worth knowing</h2><p>${esc(app.note)}</p></section>` : ''}

  <section class="app-sec">
    <h2>How you run it</h2>
    <p>${esc(app.name)} installs on its own, joins the suite through the launcher if you want it
    to, and compiles to WebAssembly for the browser. All three are the same codebase.
    None of them require Oryn Hub.</p>
  </section>

  ${others.length ? `<section class="app-sec">
    <h2>Also in ${esc(group.name.toLowerCase())}</h2>
    <ul class="siblings">${others.map((o) => `<li><a href="/apps/${o.slug}/">${esc(o.name)}</a> <span>${o.replaces ? esc(o.replaces) : 'no counterpart'}</span></li>`).join('')}</ul>
  </section>` : ''}
</article>
`,
  });
}

/* -------------------------------------------------------------- long pages */

function hub() {
  return layout({
    title: 'Oryn Hub — the launcher in a browser, on a server you own',
    description:
      'Oryn Hub is the launcher as a web application, plus storage, versions, sharing and permissions. Self-hosted, and never required by any application.',
    current: '/hub/',
    body: `
<section class="page-head">
  <h1>Oryn Hub</h1>
  <p class="lede">The launcher, in a browser, backed by storage you control. It replaces what
  SharePoint is for, and it is never required to use an application.</p>
</section>

<section class="app-sec">
  <h2>Two halves</h2>
  <p>The <strong>portal</strong> is the launcher as a web page: the applications you have, what
  you were working on, and one click into a browser build. The <strong>service</strong> behind it
  holds the files, the version history, the sharing and the permissions.</p>
</section>

<section class="app-sec">
  <h2>Hub does not render anything</h2>
  <p>Every application already carries its own engine, and the browser builds carry it too.
  So the application makes its own thumbnails and previews, and Hub stores what it is given.
  There is no image pipeline, no codec stack and no GPU on the server.</p>
  <p>That is a deliberate constraint rather than a shortcut. A server that needs a render farm
  cannot honestly be called self-hostable. Hub runs on a five-dollar box.</p>
</section>

<section class="app-sec">
  <h2>How a browser gets at your files</h2>
  <p>A browser cannot read your disk unless you hand it something. That is a security boundary,
  not a limitation to engineer around, so Hub offers several routes and lets you pick.</p>
  <div class="table-scroll" tabindex="0" role="region" aria-label="How a browser gets at your files, scrollable">
    <table class="ledger">
      <thead><tr><th scope="col">Route</th><th scope="col">What you get</th><th scope="col">Where it works</th></tr></thead>
      <tbody>
        <tr><th scope="row">File System Access</th><td>Real files and folders, with permission remembered between visits</td><td>Chrome and Edge</td></tr>
        <tr><th scope="row">Origin private storage</th><td>A fast local working area: autosave, scratch space, crash recovery</td><td>Everywhere</td></tr>
        <tr><th scope="row">Drag in, download out</th><td>The plain path that always works</td><td>Everywhere</td></tr>
        <tr><th scope="row">Your own storage</th><td>WebDAV and S3-compatible: Nextcloud, ownCloud, a NAS, a bucket</td><td>Everywhere</td></tr>
        <tr><th scope="row">Hub sync</th><td>Versions, sharing and the same documents on every device</td><td>Optional</td></tr>
      </tbody>
    </table>
  </div>
  <p class="caveat">Firefox and Safari have no real local-file access. There you work through
  drag and drop, the private storage area, downloads, or a storage connector. Said plainly here
  rather than discovered later.</p>
</section>

<section class="app-sec">
  <h2>Why WebDAV and S3 first</h2>
  <p>They are open protocols with no application review, no OAuth verification queue and no
  vendor to ask permission from, and Nextcloud, ownCloud, Synology and every object store
  already speak them. Google Drive, Dropbox and OneDrive are conveniences to add later, each
  one an application somebody has to keep verified.</p>
</section>

<section class="cta">
  <h2>Hub is not written yet.</h2>
  <p>It is the piece with no upstream to fork, because the only comparable code carries a
  licence that forbids building a competing product with it. So it is being written from
  nothing, under AGPL-3.0-or-later, so that anyone running a modified Hub as a service has to
  publish their changes.</p>
  <a class="btn ghost" href="${REPO}">Follow along in the repository</a>
</section>
`,
  });
}

function install() {
  return layout({
    title: 'Install Oryn',
    description:
      'Builds for Windows, Linux and macOS, plus browser builds. Free, open source, and honest about the unsigned-binary warnings.',
    current: '/install/',
    body: `
<section class="page-head">
  <h1>Install</h1>
  <p class="lede">Nothing is released yet. Oryn Deck is going through the import pipeline first;
  when there is a build worth installing, it appears here and on the releases page.</p>
</section>

<section class="app-sec">
  <h2>What will be published</h2>
  <div class="table-scroll" tabindex="0" role="region" aria-label="What will be published, scrollable">
    <table class="ledger">
      <thead><tr><th scope="col">Platform</th><th scope="col">Form</th><th scope="col">Signed</th></tr></thead>
      <tbody>
        <tr><th scope="row">Windows</th><td>Installer and a portable archive</td><td>Not yet</td></tr>
        <tr><th scope="row">Linux</th><td>Archive, <code>.deb</code>, <code>.rpm</code>, Flatpak</td><td>Not applicable</td></tr>
        <tr><th scope="row">macOS</th><td>Disk image</td><td>Not yet</td></tr>
        <tr><th scope="row">Browser</th><td>Nothing to install</td><td>Not applicable</td></tr>
        <tr><th scope="row">FreeBSD</th><td>Community build, best effort</td><td>Not applicable</td></tr>
      </tbody>
    </table>
  </div>
</section>

<section class="app-sec">
  <h2>About the warning you will see</h2>
  <p>Unsigned builds are the honest starting position, and they trigger a frightening dialog.
  On Windows, SmartScreen will say the publisher is unknown; choose <em>More info</em>, then
  <em>Run anyway</em>. On macOS, Gatekeeper refuses the first launch; open
  <em>System Settings</em>, then <em>Privacy &amp; Security</em>, and choose <em>Open anyway</em>.
  On recent macOS versions the old right-click shortcut no longer works.</p>
  <p>Signing costs about a hundred dollars a year per platform and buys nothing except the
  absence of that dialog. It will happen when the dialog is costing people more than the money
  does. Building the installers themselves is free, so no platform is held back by it.</p>
</section>

<section class="app-sec">
  <h2>Building it yourself</h2>
  <p>A Rust toolchain is all you need.</p>
  <pre><code>git clone ${REPO}
cd oryn
cargo build --release</code></pre>
  <p>Browser builds use Trunk: <code>cargo install trunk</code>, then
  <code>trunk build --release</code> inside an application's web crate.</p>
</section>
`,
  });
}

function parity() {
  return layout({
    title: 'How parity is measured',
    description:
      'Parity with established software, defined as something that can be measured and failed: a feature matrix in continuous integration and a month of real work.',
    current: '/parity/',
    body: `
<section class="page-head">
  <h1>How parity is measured</h1>
  <p class="lede">&ldquo;Works like Photoshop&rdquo; is a claim nobody can check. So parity here
  has to mean two specific things, and one of them cannot be gamed.</p>
</section>

<section class="app-sec">
  <h2>The tracked gate</h2>
  <p>Every application carries a feature checklist written against the software it replaces, and
  continuous integration recomputes the score on each change. The percentage on the ledger comes
  from that file. It can go down, and when a measurement stops being true the build is what
  notices.</p>
  <p>One thing about that number is worth saying plainly, because this page is about claims you
  can check. Oryn Deck's checklist came with the code. It was written and scored by the team
  that published the original, against PowerPoint for Mac 16.113, and last scored in October
  2026. Oryn recomputes the summary from the rows and fails the build when the two disagree,
  but it has not re-scored a row of its own. The code is the same code, so the figure should
  still hold &mdash; and &ldquo;should&rdquo; is doing real work in that sentence. Rows get
  re-scored as the features behind them are touched, and the month of real use below is the
  test that does not inherit.</p>
  <p>Two things found while checking it, both worth saying. The figure is a floor rather than a
  ceiling: six rows marked missing describe features the code has, and three of those were in
  the code on the day it was scored. And the denominator is inherited as well
  &mdash; it is 191 rows someone else chose to write down, not a complete map of PowerPoint.
  One feature this application ships, Photo Album, has no row at all. A percentage is only as
  honest as the list it divides by.</p>
</section>

<section class="app-sec">
  <h2>The released gate</h2>
  <p>An application is at parity when the person who built it does their real work in it for a
  month without opening the original. Not a demo, not a test file: the actual work, with the
  actual deadlines.</p>
  <p>A percentage can be flattered by counting easy features. A month of real use cannot.</p>
</section>

<section class="app-sec">
  <h2>What round-tripping has to mean</h2>
  <p>Reading a file is the easy half. The gate is that opening a document, saving it, and
  opening it again gives the document back, and that anything the application cannot represent
  is <em>reported by name</em> rather than quietly discarded.</p>
  <p>Byte-identical output is deliberately not the standard. It is unachievable for formats
  with no public specification and it fails documents that are in fact correct. Losing
  something without saying so is the real failure, and that is what is tested.</p>
</section>

<section class="app-sec">
  <h2>Formats that will never round-trip</h2>
  <p>Some formats can be read and never written, because no public specification exists:
  InDesign documents and Access databases are the clearest cases. Those are marked read-only on
  the application's own page instead of being promised and then fudged.</p>
</section>

<section class="app-sec">
  <h2>The first real number</h2>
  <p>Oryn Deck measures <strong>84%</strong> weighted breadth against Microsoft
  PowerPoint for Mac 16.113, across 191 tracked features. That figure is not a
  claim made for this page: it comes from the same checklist and the same
  command, <code>cargo xtask parity</code>, that were inherited with the code,
  and anyone can run it.</p>
  <p>It is also not a verdict that the application is finished. The score is
  weighted by priority, and the weighting is where the honesty lives: the
  features that matter most sit at 92%, the next tier at 82%, and the long tail
  of rarely-used features at 56%. A single number always hides a shape.</p>
  <p class="caveat">The second gate is not met, and no amount of checklist
  moves it. Nobody has yet done a month of real work in Oryn Deck without
  opening PowerPoint. Until that happens the ledger says 0 at parity, and 84%
  is a measurement rather than a promise.</p>
</section>

<section class="cta">
  <h2>Today the ledger reads ${COUNTS.atParity} of ${COUNTS.total}.</h2>
  <p>That number is the point of publishing it.</p>
  <a class="btn ghost" href="/apps/">See the ledger</a>
</section>
`,
  });
}

function licence() {
  return layout({
    title: 'Licence and credits',
    description:
      'Oryn is GPL-3.0-or-later, with Hub under AGPL-3.0-or-later. Derived from the ArtCraft Craft applications under MIT OR Apache-2.0, with changes made.',
    current: '/licence/',
    body: `
<section class="page-head">
  <h1>Licence and credits</h1>
  <p class="lede">Oryn is free software, and it stands on work other people published first.
  Both of those facts have consequences worth stating precisely.</p>
</section>

<section class="app-sec">
  <h2>What Oryn is licensed under</h2>
  <div class="table-scroll" tabindex="0" role="region" aria-label="What Oryn is licensed under, scrollable">
    <table class="ledger">
      <thead><tr><th scope="col">Part</th><th scope="col">Licence</th><th scope="col">Why</th></tr></thead>
      <tbody>
        <tr><th scope="row">Applications and libraries</th><td>GPL-3.0-or-later</td><td>Binaries are distributed, and a browser build is distribution too, so source has to come with them</td></tr>
        <tr><th scope="row">Oryn Hub</th><td>AGPL-3.0-or-later</td><td>Hub is a network service. Plain GPL would let someone run a modified Hub as a product and publish nothing</td></tr>
      </tbody>
    </table>
  </div>
  <p>The Affero obligation binds this project too: the Hub instance run at this domain publishes
  its modifications, the same as anyone else's.</p>
</section>

<section class="app-sec">
  <h2>Where the code came from</h2>
  <p>Most Oryn applications are forks of the ArtCraft <em>Craft</em> applications, published by
  the ArtCraft Team under MIT OR Apache-2.0 — a genuinely permissive licence, and the reason
  this project could begin at all rather than spending years reaching a starting line.</p>
  <p>Those licences, the upstream notice file and every third-party attribution are kept in the
  repository unchanged, and the build refuses to publish if any of them goes missing. As Apache
  2.0 requires, the files have been modified: product names, identifiers, file extensions,
  icons and user-visible text are all replaced, the brand assets are removed, and the combined
  work is relicensed as above.</p>
  <p class="caveat">The one-way consequence is worth being open about: because Oryn is GPL and
  upstream is permissive, upstream cannot take improvements back from this fork. That is a door
  that closes in both directions, and it was closed knowingly.</p>
</section>

<section class="app-sec">
  <h2>Trademarks</h2>
  <p>&ldquo;ArtCraft&rdquo;, the ArtCraft names, wordmarks, logos and mascot characters are
  trademarks of the ArtCraft Team. They are not licensed to this project and are not used by it.
  No affiliation or endorsement is claimed. Every brand asset was deleted on import, and a check
  in continuous integration fails the build if a single reference survives.</p>
  <p>Product names like Photoshop, Illustrator, Excel and SharePoint belong to Adobe and
  Microsoft respectively. They appear here to say plainly what each application is for.</p>
</section>

<section class="app-sec">
  <h2>Who holds the copyright</h2>
  <p>Multi-Class Holdings LLC. &ldquo;Oryn&rdquo; is not a registered trademark, which is a
  deliberate choice while nothing is being sold.</p>
</section>
`,
  });
}

/* ------------------------------------------------------------------- build */

async function page(rel, html) {
  const dir = path.join(OUT, rel);
  await mkdir(dir, { recursive: true });
  await writeFile(path.join(dir, 'index.html'), html, 'utf8');
}

async function main() {
  if (existsSync(OUT)) await rm(OUT, { recursive: true, force: true });
  await mkdir(OUT, { recursive: true });

  await page('.', home());
  await page('apps', appsIndex());
  for (const app of APPS) await page(path.join('apps', app.slug), appPage(app));
  await page('hub', hub());
  await page('install', install());
  await page('parity', parity());
  await page('licence', licence());

  for (const f of ['styles.css', 'oryn.svg', 'fonts.css']) {
    await cp(path.join(ROOT, 'static', f), path.join(OUT, f));
  }
  // The typefaces are served from here rather than from Google, so that
  // opening a page about owning your own tools is a request to this site and
  // to nowhere else.
  await cp(path.join(ROOT, 'static', 'fonts'), path.join(OUT, 'fonts'), { recursive: true });
  // The applications link to their own page as /apps/oryn-<slug>, because that
  // is the product name. The site uses the short slug, because /apps/oryn-deck
  // on orynapps.com says "oryn" twice. Both resolve.
  await writeFile(
    path.join(OUT, '_redirects'),
    APPS.map((app) => `/apps/oryn-${app.slug}/* /apps/${app.slug}/ 301`).join('\n') + '\n',
    'utf8'
  );

  await writeFile(
    path.join(OUT, '_headers'),
    `/*\n  X-Content-Type-Options: nosniff\n  Referrer-Policy: strict-origin-when-cross-origin\n  X-Frame-Options: DENY\n  Content-Security-Policy: default-src 'none'; style-src 'self'; font-src 'self'; img-src 'self'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'\n\n/styles.css\n  Cache-Control: public, max-age=3600\n\n/fonts/*\n  Cache-Control: public, max-age=31536000, immutable\n`,
    'utf8'
  );

  const urls = ['', 'apps', 'hub', 'install', 'parity', 'licence', ...APPS.map((a) => `apps/${a.slug}`)];
  await writeFile(
    path.join(OUT, 'sitemap.xml'),
    `<?xml version="1.0" encoding="UTF-8"?>\n<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">\n${urls
      .map((u) => `  <url><loc>https://orynapps.com/${u}${u ? '/' : ''}</loc></url>`)
      .join('\n')}\n</urlset>\n`,
    'utf8'
  );
  await writeFile(path.join(OUT, 'robots.txt'), 'User-agent: *\nAllow: /\nSitemap: https://orynapps.com/sitemap.xml\n', 'utf8');

  console.log(`built ${urls.length} pages into site/dist`);
  // Every page links to the repository. Shipping the placeholder means shipping that many dead
  // links, so say it here rather than leaving it to whoever clicks one.
  if (isPlaceholderRepo) {
    const links = await pageLinkCount(REPO);
    console.warn(
      `\nWARNING: ${links} link${links === 1 ? '' : 's'} point at ${REPO}, which does not exist.\n` +
        `Build with ORYN_REPO_URL=https://github.com/owner/name to point them somewhere real.\n` +
        `This build is fine to look at locally and is not fit to deploy.`,
    );
  }
}

main().catch((e) => {
  console.error(e);
  process.exit(1);
});

/// Counts how many times the built pages link to a URL, so the warning can be specific.
async function pageLinkCount(url) {
  let count = 0;
  for (const file of await readdir(OUT, { recursive: true })) {
    if (!file.endsWith('.html')) continue;
    const text = await readFile(path.join(OUT, file), 'utf8');
    count += text.split(`"${url}`).length - 1;
  }
  return count;
}
