# Oryn Suite — Design

Date 2026-12-09. Status: awaiting owner approval.

## Intent

Own creative + productivity app suite. 100% open source, free, no paid tier, no telemetry.
Hard-forked from `storytold/*craft` (MIT OR Apache-2.0) → rebranded **Oryn**. Plus new apps
upstream lacks, plus self-hosted server spine. End goal per app = **parity w/ mainstream
counterpart** (Photoshop, Premiere, Figma, Word, Access, SharePoint...), not "a working editor".

### Why

Four pulls, all stated by owner, all equal weight:
1. Own the tools — no vendor can revoke, discontinue, or re-license them.
2. Licensing — free forever, open, self-hostable.
3. Building it — the work itself is wanted, not just the result.
4. Integration — suite + server + web, one system, expandable to dozens of apps.

Trigger: MS killed Publisher (13 Oct 2026) + Access Services (Apr 2018). Discontinuation risk
is the thing being designed out.

## Goals

- **Fork 22 apps** from `storytold` → Oryn naming. Apps: artcraft(engine), anicraft, autocraft,
  cadcraft, craft-anything, craft-launcher, deckcraft, designcraft, effectcraft, figcraft,
  filmcraft, gridcraft, lightcraft, loopcraft, materialcraft, pdfcraft, photocraft, soundcraft,
  stencilcraft, texturecraft, vectorcraft, wordcraft. + shared libs craft-libs, craft-fonts,
  craft-i18n, craft-extensions, craft-ai-integrations, craft-font-index.
- **3 new apps** (no upstream exists): **Oryn Base** (Access parity), **Oryn Mail**,
  **Oryn Solid** (3D CAD). Mail+Solid exist as ArtCraft binaries on owner's disk but are
  UNPUBLISHED → no source to fork.
- **Oryn Hub = the launcher, on the web** (owner, 2026-12-09). Web-hosted. Two faces, one app:
  - **Portal** — app grid, open recent, launch a web app. The browser equivalent of the
    desktop launcher.
  - **Service** — storage, versioning, sharing, perms, search, app registry. **SharePoint
    parity lives here.**
  Written from scratch (see Constraints: `artcraft-services` is off-limits). Forked desktop
  launcher stays a separate artifact, for installed apps.
  *My reading, to confirm:* "entirely webhosted" = Hub is a web app someone hosts; owner runs
  an instance at orynapps.com; anyone may host their own. NOT "only we host it" — that would
  overturn the self-host non-goal.

- **Web file access — layered, no single mechanism suffices.** A browser cannot see files
  unless the user hands them over; that is a security boundary, not a gap.
  | Layer | Gives | Works on |
  |---|---|---|
  | File System Access API | real local files/dirs, handles persisted in IndexedDB | Chromium only |
  | OPFS | sandboxed working store: autosave, scratch, crash recovery | all |
  | drag-drop in / download out | universal baseline | all |
  | remote storage connectors | the user's OWN storage | all |
  | Hub sync | versioning, sharing, cross-device | optional |

  Connectors: **WebDAV + S3-compatible FIRST** — open protocols, no OAuth app-verification
  gauntlet, no privacy review, and Nextcloud/ownCloud/Synology/Hetzner/NAS already speak them.
  Drive/Dropbox/OneDrive are later conveniences, each an OAuth app to maintain and get verified.
  **Firefox + Safari have no real local-FS access** → those users get drag-drop, OPFS, download
  or a connector. Known and accepted, not a bug to chase.
- **Web builds** of apps. egui → WASM already a shipping upstream target. Hub serves them.
  Eventual public hosting at orynapps.com.
- **Full round-trip** industry formats (`.psd .docx .xlsx .pptx .ai .svg .dxf .dwg .indd
  .accdb` ...). Open AND re-save faithfully. Chosen by owner over native-only/import-only.
- **Platform contract** s.t. app #30 is cheap. Fork `craft-extensions` early (still provisional
  upstream, nothing ships it yet → we can shape it).
- **THREE delivery modes per app, all first-class** (owner, 2026-12-09):
  1. **Standalone install** — one app, installed alone, fully usable. No suite, no launcher,
     no Hub.
  2. **Via launcher** — suite experience, shared store, cross-app handoff.
  3. **Web app** — browser, no install, usable on its own.
  Web builds are **NOT thin clients for the desktop app**. Each is the app, running in a
  browser. Consequence: **no app may require the launcher or Hub for core function.** Shared
  services (fonts, extensions, themes, i18n) degrade gracefully when absent. Web build must
  work from plain static hosting w/ local file access (File System Access API / OPFS), Hub
  optional. Upstream already holds this property ("an app with no launcher can still install
  from a file") → inherited, must not be broken.
- **Parity measured**, not claimed. Per-app scored feature matrix vs named counterpart +
  round-trip corpus as hard gate.

## Non-goals

- NOT tracking upstream. Hard fork, owner's call. Upstream = read-only remote for mining only.
- NOT using `artcraft-services` (license forbids — see Constraints).
- NOT using unlicensed storytold repos: `artcraftx`, `crafthub`, `craft-wiki`, `craft-skills`,
  `craft-common-actions`, `craft-pr-review-tool`, `craft-repo-status-app`, `craft-arc-runner`,
  `font-preview-service`, `storyteller-*`. No license = all rights reserved.
- NOT SaaS-gated. Self-host must stay first-class; hosted = convenience, never the only path.
- **Hub NEVER required.** Not for install, not for launch, not for core editing, not for the
  web build. Hub adds storage/versioning/sharing/registry; it never gates the app.
- NOT a paid tier, donation nag, or model-reseller funnel.
- NOT maintaining upstream's multi-repo split.

## Anti-goals (failure even if it ships)

- Visibly ArtCraft w/ a new logo. No divergence = no project.
- Parity asserted but unmeasured.
- Attribution/trademark violation. Legally fatal + ethically wrong.
- 22 forks drifting into 22 incompatible architectures → suite stops being a suite.
- Hub becomes a file locker instead of the platform apps register into.

## Constraints

**License — inherited apps.** Dual **MIT OR Apache-2.0**. Permits fork/modify/rename/
redistribute/sell. Obligations: keep `LICENSE-MIT` + `LICENSE-APACHE`, keep `NOTICE`, keep
`ATTRIBUTION.md`, state changes made, preserve 3rd-party notices (Inter, JetBrains Mono, Lucide,
SCOWL, libfacedetection, sctk-adwaita, craft-i18n...).

**Trademark — hard carve-out.** NOTICE: *"The ArtCraft name, wordmark and logos in docs/brand/
are trademarks of the ArtCraft Team. They are not open source."* → `docs/brand/` MUST be deleted
on import. No ArtCraft name/wordmark/logo/mascot anywhere. App icons under
`assets/app-icon/**/ai.storyteller.*` → replace. Rename is a compliance requirement, not taste.

**`artcraft-services` OFF-LIMITS.** Self-described "fair source (WIP)". Forbids: selling it,
*"using the ArtCraft code to develop a competing business or product"*, removing their donation/
community/paid-model links. → Hub is 100% our code. Do not read it for implementation detail;
clean-room only.

**Other license notes.** `acadrust` MPL-2.0 (DXF/DWG) → file-level copyleft, GPL-compatible
via MPL §3.3 secondary-license clause, keep as its own crate.
`harfbuzz` fork = "other" (HarfBuzz's own MIT-ish) → verify before bundling.
`tokencraft` AGPL-3.0 → now license-compatible given our outbound GPL/AGPL, but still out of
scope; pull in only if actually needed.

**Outbound license + copyright (owner, 2026-12-09).**
- **Copyright holder = Multi-Class Holdings LLC.** Oryn is a brand/DBA of the LLC, alongside
  One Geek Candles, Power Up Vending, Ink & Iron Apps. Every file header + the trademark
  applicant carry the LLC. NOTE: adding Oryn to the LLC's own records is a
  `~/multiclass-holdings` change → belongs to the **`multiclass-holdings` session**, not here.
- **Outbound = GPL family** (owner's call, over inherited MIT/Apache).
  Legally clean: MIT → GPL and Apache-2.0 → GPLv3 are both one-way compatible. Inherited files
  keep their MIT/Apache headers, `LICENSE-MIT`/`LICENSE-APACHE`, `NOTICE`, `ATTRIBUTION.md`;
  the **combined work** is GPL. Must state changes made (Apache §4(b)).
- **Accepted consequence:** the wall is one-way. Upstream (Apache/MIT) **cannot absorb our
  improvements back**. We can keep mining them; they cannot mine us. Consistent w/ the hard-fork
  decision, but it is a door that closes both ways.
- **SPLIT (my call, owner delegated 2026-12-09):**
  - **Apps, shared libs, format crates, web builds → `GPL-3.0-or-later`.** Binaries are
    distributed; WASM served to a browser is also distribution → GPLv3 already compels source.
  - **Oryn Hub (server code) → `AGPL-3.0-or-later`.** Hub is a network service; plain GPL
    leaves the SaaS hole (run a modified Hub as a hosted product, publish nothing). AGPL §13
    closes it. GPLv3 §13 expressly permits combining with AGPLv3, so Hub may link the suite's
    GPL crates — no conflict.
  - `-or-later` on both: a future GPLv4 is then usable without relicensing ~30 crates.
  - Per-file SPDX headers; `REUSE`-style compliance checked in CI.

**Stack inherited.** Pure Rust, egui (forked), wgpu, winit, cpal. Targets macOS/Windows/
Linux/FreeBSD/Web. Keep it — it is already the "one core, native + WASM, one view layer"
architecture we'd otherwise have to build.

**Resourcing.** Solo owner + AI agents. Drives monorepo + atomic refactors + heavy CI.

**Fixed identifiers.** GitHub org `oryn-apps`. Local repo `D:\Coding\orynapps`. Domain
`orynapps.com` ONLY (~$12/yr; owner declined the $24 two-domain option — `.dev` was
squatter insurance only, and all six `orynapps.*` TLDs were free as of 2026-12-09).
Subdomains cover the rest: `docs.`, `hub.`, app web builds. App id `com.orynapps.<app>`.
Registrar + DNS = **Cloudflare** (owner's acct, registering 2026-12-09). Owner already runs
CF Tunnel + CF Access (`ironshelf` pattern) → Hub dev/self-host exposure and later public
hosting ride existing infra, no open ports, no new vendor.

## Approaches

### 1. Build from scratch vs fork

Pre-discovery options were native-only formats / import-only / full round-trip, all from zero.
**Rejected — moot.** Recon (`gh api orgs/storytold`) found the whole suite already open source
under MIT/Apache. Building 22 editors from zero when a permissive, actively-developed
implementation exists = pure waste. **Chosen: fork.**

### 2. Architecture (if we had built it)

- **A** Rust core + native shells, web later via WASM → web becomes a port.
- **B** Web-first TS core, desktop = Tauri wrapper → hits perf ceiling, WASM kernels needed anyway.
- **C** Rust core → native AND WASM, one web-tech view layer, server links same core.

**Chosen: C — and inherited free.** egui is native+web by construction; upstream already ships
a web build. Format crates serve desktop + web + Hub from one impl: `format-psd` written and
conformance-tested ONCE.

### 3. Fork strategy

- **Tracking fork** — upstream remote, periodic rebase, renames confined to thin branding layer
  (consts crate + build-time product name, no crate renames). Keeps inheriting upstream work
  (20 repos pushed on 2026-12-10 alone). Cost: permanently visibly downstream; every upstream
  refactor is a merge.
- **Hybrid** — track upstream for the 22, hard-own all new code.
- **Hard fork** — detach fully, rename aggressively, own everything.

**Chosen: HARD FORK** (owner's decision, after hybrid was recommended). Owner accepts re-doing
upstream's ongoing parity work; will revisit upstream to mine features.
**Mitigation (my call):** add `upstream` as read-only remote in the import of every forked
subtree on day one. Costs nothing; keeps `git log -p upstream/main -- <path>` useful for years.
Cherry-picking gets strictly harder the longer there's no remote at all.

### 4. Naming system

- **A** shared suffix (`*Smith`, `*Forge`) — mirrors upstream, self-naming, but crowded + weak mark.
- **B** shared prefix + plain descriptor (Adobe/Affinity model).
- **C** distinct names per app (Word/Excel/Access model) — 25 names to invent + clear, nothing
  self-names.

**Chosen: B.** (i) Parity is the goal and a plain descriptor advertises it — "Oryn Photo" needs
no explanation, "PixelSmith" needs a sentence. (ii) Dozens of future apps → naming must cost
zero. (iii) One mark to own, all equity compounds into one word.

Brand word: invented lane chosen over material/optics/structure/old-craft lanes.
**Oryn** selected from 9 candidates.

Namespace verified 2026-12-09:
- FREE: gh orgs `oryn-apps`/`orynhub`/`orynsuite`/`getoryn`; all six `orynapps.*` TLDs;
  `oryn.io`, `orynhub.dev`; crates `oryn-photo`, `oryn-vector`, `oryn-base`, `orynsuite-core`.
- TAKEN: `oryn.com`, `oryn.dev`, gh user `oryn`, npm `oryn` (stub v1.0.0 desc "TBD"),
  crates `oryn` + `oryn-core` (dead test-selection tool, 24/90 downloads, last touched Jun 2026).
- Impact: nil. Monorepo builds on path/git deps; crates.io only needed if publishing libs
  publicly → then `orynsuite-core`.
- **OPEN RISK:** no trademark search done. Hobby crate ≠ conflict, but clear the mark before
  spending on logo/identity.

### 5. Repo layout

- **Multi-repo** (upstream's model, ~22 app repos + lib repos + corpus repos). Their reasons:
  per-app stars as distribution (craft-anything 51k), scoped issues/releases/CI for outside
  contributors. Cost: cross-cutting change touches N repos; needs inter-repo pin files
  (upstream has `craft-i18n.rev`); CI × N.
- **Monorepo** — one cargo workspace, everything.
- **Monorepo + carve-outs.**

**Chosen: monorepo + carve-outs.** Rename = 1 atomic commit vs 22 coordinated PRs. Shared-core
changes land atomically → the pin-file class of work disappears. One CI, one toolchain pin, one
`cargo test` over suite + corpora. Agents work far better in one tree. Squash-on-import drops
~4 GB inherited history to a snapshot. Reversible direction: `git filter-repo` splits an app out
later; merging 22 repos later is not easy.

Carve-outs (own repos): forked 3rd-party deps (egui, wgpu, winit, cpal, harfbuzz — keep
rebasable on their REAL upstreams), binary test corpora, website.

Owner's reason for multi-repo (per-app stars) is acknowledged and deferred: split an app out
once it earns its own community.

## Decisions (settled)

| Topic | Decision |
|---|---|
| Brand | **Oryn**, own brand — NOT under Ink & Iron Apps |
| Naming | `Oryn <Descriptor>` — Oryn Photo, Oryn Vector, Oryn Sheets, Oryn Base, Oryn Film, Oryn Hub |
| GitHub | org `oryn-apps`, single monorepo |
| Local | `D:\Coding\orynapps` |
| Domain | `orynapps.com` only; subdomains for docs/hub/web builds |
| Copyright | **Multi-Class Holdings LLC** (Oryn = brand/DBA of the LLC) |
| License out | apps/libs `GPL-3.0-or-later`; Hub `AGPL-3.0-or-later`. Free, no paid tier |
| Delivery | 3 first-class modes per app: standalone install · launcher · web app. Hub never required |
| Fork | hard fork, squash on import, `upstream` kept read-only |
| Formats | full round-trip |
| Architecture | inherited Rust/egui, native + WASM, one view layer |
| Server | Oryn Hub, clean-room, ours |
| Parity | scored matrix per app vs named counterpart; corpus = hard gate |

## Left to the builder

1. **Workspace/crate graph.** Naming scheme for ~30 app crates + shared crates. Whether app
   crates keep upstream internal crate names (cheaper import) or get renamed (cleaner identity).
2. **Branding layer mechanism.** Even in a hard fork, product name/icon/extension should come
   from one place, not be sprinkled. Design it once.
3. **File extension scheme.** Per-app (`.orynphoto`) vs one container (`.oryn` + type tag).
4. **Oryn Hub stack.** Rust (axum/actix?), storage backend, auth model, versioning scheme,
   search index, app-registry contract, how web shells are served + updated.
5. **Oryn Base engine.** SQLite vs own store. `.accdb`/ACE reader scope — undocumented format,
   decide how far round-trip goes. Form + report designer model. Scripting language (do NOT
   emulate VBA; embed something sane).
6. **Parity matrix format.** Where it lives, how scored, how CI reports it.
7. **Which apps get web builds first.** Upstream's extension pilots run EffectCraft → FigCraft →
   PhotoCraft; our order may differ.
8. **CI strategy.** Upstream runs self-hosted ARC runners (their runner repo is unlicensed).
   Decide GH-hosted vs self-hosted; 4 GB+ of corpora affects this.
9. **Visual identity.** Logo, icon set, palette, type. Needs a real design pass; brand assets
   must be 100% ours (upstream's are trademarked and get deleted).
10. **Suggested first slice.** Prove the fork+rename pipeline end-to-end on ONE small app before
    batching 21 more. Candidates by size: `soundcraft` (14 MB), `deckcraft` (17 MB),
    `anicraft` (19 MB). Deliverable = builds, runs, renamed, license-compliant, CI green.

## Hosting plan

Four separate things, four answers. Cost ≈ $0 beyond the domain.

| Thing | Where | Cost |
|---|---|---|
| `orynapps.com` landing + docs | Cloudflare Pages | free |
| Installers / releases | GitHub Releases (public repo = unmetered) | free |
| Web app builds (WASM) | Cloudflare Pages, same project | free |
| Oryn Hub dev/dogfood instance | owner's existing **vps** | already paid |

Static assets do NOT live on owner hardware — edge-hosted is simply correct, not a
self-host compromise. Paid hosting deferred until real users depend on uptime.

**Do NOT make the desktop CF tunnel the permanent public path.** Residential ISP, reboots,
and that box's TP-Link TX30U has documented WPA-rekey dropouts. Tunnel from the vps.

## Builder-check resolutions (my calls, 2026-12-09)

Settled without owner input; owner may override any of them.

1. **Hub tenancy.** v1 = **single-tenant self-host**. Public multi-tenant explicitly OUT of
   scope for v1 (changes auth, quota, abuse, backup, data-protection exposure). A hosted
   instance stays a convenience path, never the only path. Registry contract must not assume
   single-tenant forever → leave a tenant id in the schema, unused.
2. **Round-trip pass criterion.** NOT byte-identical. Gate = **semantic round-trip with no
   silent loss**: open → save → reopen yields an equivalent document, every unsupported
   feature is enumerated in a machine-readable report, and anything dropped is reported, never
   dropped quietly. Raster comparisons use a stated pixel-diff tolerance per format.
3. **Format tiering.** `.indd` is **import-only** — no public spec, and `indd-utils` is a
   one-way INDD→IDML reader. Same posture for any format with no write path. Round-trip
   promises apply only to tiered-as-round-trip formats; the tier list is per-app and lives
   beside the parity matrix.
4. **Corpora.** Upstream corpora (`photocraft-corpus`, `cadcraft-corpus`, `effectcraft-corpus`,
   `anicraft-corpus`) are Apache-2.0 and at least partly **self-generated by script** → safe
   to fork as public carve-outs. Rule going forward: **synthetic/self-authored fixtures are
   public; third-party real-world files stay local and are never redistributed.** Repo license
   does not launder someone else's copyrighted `.psd`/`.docx`.
5. **Divergence (anti-goal scope).** The anti-goal applies to the **suite**, not per app. It is
   satisfied by Hub + 3 new apps + the platform contract + the parity program. No per-app
   differentiation thesis required.
   Consequence for upstream mining: **do not restructure or rename internal crates/paths on
   import.** Keep upstream's layout so `git log -p upstream/main -- <path>` keeps working.
   Rebranding touches product-facing identity only (names, icons, extensions, strings, ids).
   Mining value decays as code diverges functionally; that decay is accepted, gratuitous early
   decay is not.
6. **Release matrix.** **Windows, Linux, macOS, Web all release-blocking, all $0.** Public repo
   → GH Actions runners (incl. macOS) are free and unmetered, so BUILDING every installer costs
   nothing. FreeBSD = best-effort, community, never blocking.
   **Signing ≠ building.** Unsigned ships fine; it only costs a scary dialog:
   - macOS unsigned → Gatekeeper blocks first launch ("Apple cannot check it for malicious
     software"); user must do System Settings → Privacy & Security → Open Anyway. The old
     right-click→Open bypass is gone on Sequoia+, so friction is worse than it used to be.
   - Windows unsigned → SmartScreen warning → More info → Run anyway.
   Signing + notarization is **UX polish, deferred** until the dialogs measurably cost users.
   **Mobile/tablet OUT of scope** — 22 desktop-shaped egui UIs are being forked; revisit only
   as a deliberate program, never as a drive-by.
   **Crash reporting:** opt-in, local-first, no third-party telemetry vendor. Auto-update via
   GitHub Releases, not Hub (Hub must stay optional).
7. **`craft-ai-integrations`:** keep, restricted. **BYO key + local models only.** No default
   hosted provider, no reseller funnel, no donation nag — those are the pieces upstream's
   services license exists to protect, and the pieces the non-goals forbid.
8. **Public vs private repo:** **private until the first app is fully de-branded and
   license-compliant**, then public. Avoids publishing a trademark violation while the import
   pipeline is still being proven. Not a change of intent — the suite ships public.
9. **Mail/Solid clean-room rule.** ArtCraft's unpublished MailCraft/SolidCraft binaries on the
   owner's disk are **proprietary and must NOT be inspected, disassembled or feature-inventoried**
   for these builds. Specify both apps from the named mainstream counterpart only. (Upstream's
   own `craft-anything` inspects *public* software by its authors' choice; that is not a licence
   for us to inspect *their* private binaries.)

## Owner answers (all settled 2026-12-09)

1. **Co-editing: OUT for v1.** Apps stay single-writer; Hub is checkout/version-based.
   Mitigation (my call): document state stays **addressable + patchable** (stable node ids,
   diffable ops) so CRDT/OT is not precluded later. Do NOT build CRDT now.
2. **Budget: $0 for v1.** Everything needed is free:
   - repo public after first app is compliant → **GH Actions free + unmetered on standard
     runners for public repos**, Windows and macOS included → CI cost question dies.
   - Cloudflare Pages free; GH Releases free; vps already paid.
   - **Do NOT self-host runners.** Owner hardware is the contended/flaky part.

   Forced spends, in order of arrival — NONE of them gate a release:
   Apple Developer Program $99/yr (removes the Gatekeeper dialog; building macOS is already
   free) → Windows code-signing ~$120–400/yr (removes SmartScreen) → GH LFS $5/mo per 50 GB
   (only if corpora outgrow git).
   **Caveat:** Azure Trusted Signing (the ~$120 option) needs ~3 yrs verifiable org history —
   if the LLC is newer, it's a traditional OV cert + hardware token, the ~$400 end.
   **Rule:** generate fixtures, don't store them. 4 GB of binaries in git is what creates the
   LFS bill; `anicraft-corpus` upstream is already script-generated — copy that.
   **Ceiling: $200/yr discretionary, nothing before real users.**
   **STILL NEEDED:** vps CPU/RAM/disk → decides whether server-side rendering is in v1.
3. **Breadth-first forking, depth-first parity.**
   - Fork **all 22 early**. Mechanical: one pipeline, one atomic rename commit. Forking later
     = re-running the pipeline and re-doing the rename per app. Breadth is cheap.
   - Drive **parity depth on one or two apps at a time**. That is where the years go.
   - **"At parity" = two gates.** *Tracked:* scored matrix per app vs counterpart, in CI,
     progress visible. *Released:* **owner does real work in it for a month without opening
     the original.** The only gate that cannot be gamed.
4. **Oryn Base: LAST.** No live `.accdb`/`.pub` dependency. Principled, not urgent.
5. **Counterparts: Mail → Outlook. Solid → SolidWorks** ("industry standard").
   Both are the largest builds in the suite and neither has upstream source. Scoped:
   - **Mail:** IMAP/SMTP/JMAP + CalDAV/CardDAV first → Exchange Graph/EWS later → PST/OST
     import read-only. Calendar + contacts in scope by definition.
   - **Solid:** parametric sketcher → part modeling → STEP/IGES/DXF. **Assemblies and
     drawings explicitly NOT v1.** FreeCAD has chased this 20 yrs and is not there.
6. **No trademark registration** (nothing is being sold). Rename proceeds, no hold.
   **Accepted risk:** a third party could register Oryn later and force a rename; the branding
   layer absorbs code/UI, but not the GitHub org, the domain, or published crate names.
   Copyright still sits with the LLC — copyright needs no registration.

## Hub v1: NO server-side rendering (settled 2026-12-09)

**vps measured** (Contabo, Seattle; KVM guest; reported by the `afterbills` session):
8 vCPU "AMD EPYC (with IBPB)" · 23 GiB RAM but **only ~12 GiB available** · 8 GiB swapfile
with **3.8 GiB already in use** · `/` and `/home` share `/dev/sda1`, 290 G, 203 G used,
**88 G free (70%)** · uptime 8 d, load 2.55/2.83/2.52 → ~1/3 of cores busy at rest.
Already resident: 64 systemd services; docker (byparr, gatus, hq-office(+tailnet), karakeep
+meilisearch+chrome, tautulli, seerr, recyclarr, vaultwarden); **Postgres 17 for Lodestone**
is the heaviest (shared-buffer RSS double-counted across backends, 2 backends ~14% CPU each);
writerbrain mcp-server ~1.1 G; a bun server ~0.4 G; ~8 Claude Code sessions ~1.7 G total.

**Decision: Hub does NOT render. Clients do.**
Every app already contains its render engine and is compiled to WASM → the **app generates its
own thumbnail/preview on save and uploads it**; Hub stores what the app produced. No PSD
flatten, no video thumbnailing, no PDF rasterize on the server, in v1 or by default.

Why this is the right answer, not a workaround: Hub's whole pitch is that anyone can self-host
it. A Hub that needs a render farm makes self-hosting false for almost everyone. Client-side
render keeps Hub runnable on a Pi or a $5 box.

Consequences: Hub v1 is I/O + metadata only → small RAM, no GPU, no codec stack.
If server render is ever added it is an **optional worker**, separate process, opt-in, with
`MemoryMax` + `nice` + one-job-at-a-time, and pointed at a different box by default.
Disk: Hub storage on this vps needs a quota (88 G free, 70% used). Corpora do NOT live there.

## Still open

- **Which app is the Phase-0 proof slice** — left to builder; candidates `soundcraft` (14 MB),
  `deckcraft` (17 MB), `anicraft` (19 MB). Gate: installs standalone, runs with no launcher and
  no Hub, builds to web, license-compliant, CI green.
- **Which app gets parity depth first** after the fork sweep.
