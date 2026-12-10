// Checks the built site. Run it after build.mjs:
//   node site/build.mjs && node site/check.mjs
//
// Every rule here is one that was broken once. The tables that scroll sideways on a phone had no
// way in from a keyboard; the pages linked to an organisation that does not exist; a page was
// once left out of the sitemap. A generated site makes the same mistake on all 32 pages at once,
// which is the argument for checking the output rather than reading the generator.
//
// It parses with regular expressions on purpose: the markup is written by build.mjs in this same
// directory, so the shapes are known, and a dependency-free check is one that still runs in five
// years.

import { readdir, readFile } from 'node:fs/promises';
import { existsSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const ROOT = path.dirname(fileURLToPath(import.meta.url));
const OUT = path.join(ROOT, 'dist');

/** Hosts the pages may link to. Anything else is a tracker or a CDN arriving by accident. */
const ALLOWED_HOSTS = new Set(['github.com']);

const failures = [];
function fail(page, message) {
  failures.push(`${page}: ${message}`);
}

/** The text of every tag of one name, with its attributes. */
function tags(html, name) {
  return [...html.matchAll(new RegExp(`<${name}\\b([^>]*)>`, 'gi'))].map((m) => m[1]);
}

function attribute(attrs, name) {
  const m = attrs.match(new RegExp(`${name}="([^"]*)"`, 'i'));
  return m ? m[1] : null;
}

function checkPage(page, html) {
  const lang = attribute(tags(html, 'html')[0] ?? '', 'lang');
  if (!lang) fail(page, 'the html element has no lang');

  const h1s = [...html.matchAll(/<h1\b/gi)].length;
  if (h1s !== 1) fail(page, `${h1s} h1 elements, expected exactly one`);

  const levels = [...html.matchAll(/<h([1-6])\b/gi)].map((m) => Number(m[1]));
  for (let i = 1; i < levels.length; i += 1) {
    if (levels[i] - levels[i - 1] > 1) {
      fail(page, `heading level jumps from h${levels[i - 1]} to h${levels[i]}`);
      break;
    }
  }

  for (const attrs of tags(html, 'img')) {
    if (attribute(attrs, 'alt') === null) fail(page, `an img has no alt: <img${attrs}>`);
  }

  for (const landmark of ['main', 'nav', 'footer', 'header']) {
    if (!new RegExp(`<${landmark}\\b`, 'i').test(html)) fail(page, `no <${landmark}> landmark`);
  }

  // A box that scrolls sideways is unusable from a keyboard unless it can be focused, and
  // unnamed to a screen reader unless it says what it holds.
  for (const attrs of tags(html, 'div')) {
    if (!/class="[^"]*\btable-scroll\b/.test(attrs)) continue;
    if (attribute(attrs, 'tabindex') !== '0') fail(page, 'a scrolling table cannot be focused (no tabindex="0")');
    if (attribute(attrs, 'role') !== 'region') fail(page, 'a scrolling table is not a region');
    if (!attribute(attrs, 'aria-label')) fail(page, 'a scrolling table has no name');
  }
}

function checkLinks(page, html, have, dirs) {
  for (const m of html.matchAll(/(?:href|src)="([^"]+)"/g)) {
    const href = m[1];
    if (href.startsWith('mailto:') || href.startsWith('#') || href.startsWith('data:')) continue;
    if (/^https?:\/\//.test(href)) {
      const host = new URL(href).host;
      if (!ALLOWED_HOSTS.has(host)) fail(page, `links to ${host}, which is not an allowed host`);
      continue;
    }
    let target = href.split('#')[0].split('?')[0];
    if (!target) continue;
    if (!target.startsWith('/')) {
      const dir = path.posix.dirname('/' + page);
      target = path.posix.normalize(path.posix.join(dir, target));
    }
    const asDir = target.endsWith('/') ? target : target + '/';
    if (have.has(target) || dirs.has(asDir)) continue;
    fail(page, `links to ${href}, which is not in the build`);
  }
}

async function main() {
  if (!existsSync(OUT)) {
    console.error('site/dist is not there. Build it first: node site/build.mjs');
    process.exit(1);
  }
  const entries = await readdir(OUT, { recursive: true, withFileTypes: true });
  const files = entries.filter((e) => e.isFile()).map((e) => path.posix.join(path.relative(OUT, e.parentPath).split(path.sep).join('/'), e.name).replace(/^\/+/, ''));
  const have = new Set(files.map((f) => '/' + f));
  const dirs = new Set(files.filter((f) => f.endsWith('index.html')).map((f) => '/' + f.slice(0, -'index.html'.length)));
  const pages = files.filter((f) => f.endsWith('.html'));

  for (const page of pages) {
    const html = await readFile(path.join(OUT, page), 'utf8');
    checkPage(page, html);
    checkLinks(page, html, have, dirs);
  }

  // Every page in the sitemap, and nothing in the sitemap that is not a page.
  const sitemap = await readFile(path.join(OUT, 'sitemap.xml'), 'utf8');
  const listed = new Set(
    [...sitemap.matchAll(/<loc>([^<]+)<\/loc>/g)].map((m) => new URL(m[1]).pathname),
  );
  const expected = new Set(pages.map((p) => '/' + p.replace(/index\.html$/, '')));
  for (const page of expected) if (!listed.has(page)) fail('sitemap.xml', `${page} is missing`);
  for (const page of listed) if (!expected.has(page)) fail('sitemap.xml', `${page} is not a page`);

  if (failures.length) {
    console.error(`site check: ${failures.length} problem${failures.length === 1 ? '' : 's'}\n`);
    for (const f of failures) console.error(`  ${f}`);
    process.exit(1);
  }
  console.log(`site check: ${pages.length} pages, no problems`);
}

await main();
