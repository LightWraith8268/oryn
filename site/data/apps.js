// Single source of truth for the app ledger.
//
// `parity` is the measured percentage against `replaces`. It is written here,
// and the gate checks it: one test asserts the figure equals the percentage
// `cargo xtask parity` computes from that app's checklist, and another refuses
// a non-zero figure for an app that has no checklist computing one. `state` is
// derived, never written by hand.
//
// Honesty rule: a number here is either measured or 0. Never aspirational.
// A number may go down. If a measurement stops being true, the build is what
// notices — that is the whole point of publishing the ledger.

export const GROUPS = [
  { id: 'picture', name: 'Picture', blurb: 'Raster, raw and vector work.' },
  { id: 'layout', name: 'Layout', blurb: 'Pages, decks, documents and type.' },
  { id: 'motion', name: 'Motion', blurb: 'Timelines, compositing and sound.' },
  { id: 'dimension', name: 'Dimension', blurb: 'Drafting, solids and surfaces.' },
  { id: 'data', name: 'Data', blurb: 'Tables, records and mail.' },
  { id: 'system', name: 'System', blurb: 'The pieces that hold the suite together.' },
];

// origin: 'forked'  — imported from an upstream MIT/Apache app
// origin: 'new'     — written for Oryn, no upstream exists
export const APPS = [
  // ---------- Picture ----------
  {
    slug: 'photo', name: 'Oryn Photo', group: 'picture', origin: 'forked',
    replaces: 'Adobe Photoshop', parity: 0,
    formats: ['.psd', '.psb', '.tiff', '.png', '.jpg', '.webp'],
    summary: 'Layered raster editing: masks, blend modes, adjustment layers, smart selection.',
    note: 'The largest round-trip surface in the suite. PSD blend modes and layer effects are the long pole.',
  },
  {
    slug: 'light', name: 'Oryn Light', group: 'picture', origin: 'forked',
    replaces: 'Adobe Lightroom', parity: 0,
    formats: ['.dng', '.cr3', '.nef', '.arw', '.raf'],
    summary: 'Non-destructive raw development with a catalogue: exposure, tone curves, lens profiles.',
    note: 'Edits are stored as instructions, never baked into the file.',
  },
  {
    slug: 'vector', name: 'Oryn Vector', group: 'picture', origin: 'forked',
    replaces: 'Adobe Illustrator', parity: 0,
    formats: ['.svg', '.ai', '.eps', '.pdf'],
    summary: 'Bézier drawing, boolean shape operations, gradient meshes and live effects.',
    formatNote: '.ai reads; writing stays SVG and PDF.',
  },
  {
    slug: 'texture', name: 'Oryn Texture', group: 'picture', origin: 'forked',
    replaces: 'Substance Painter', parity: 0,
    formats: ['.png', '.exr', '.tiff'],
    summary: 'Paint directly on 3D models and bake the result to PBR texture sets.',
  },
  {
    slug: 'material', name: 'Oryn Material', group: 'picture', origin: 'forked',
    replaces: 'Substance Designer', parity: 0,
    formats: ['.exr', '.png'],
    summary: 'Build materials as a node graph and export channel maps at any resolution.',
  },

  // ---------- Layout ----------
  {
    slug: 'deck', name: 'Oryn Deck', group: 'layout', origin: 'forked',
    // Measured by `cargo xtask parity`: weighted breadth across 191 features
    // against Microsoft PowerPoint for Mac 16.113. Inherited with the fork,
    // along with the harness that produced it and can reproduce it.
    replaces: 'Microsoft PowerPoint', parity: 84, active: true,
    formats: ['.oryndeck', '.pptx', '.potx', '.ppsx', '.pdf'],
    summary: 'Slides, masters, speaker notes, transitions and PDF export.',
    note: 'First app through the import pipeline, because it proves a real round-trip format and a working web build. The 84% is a breadth score from the feature checklist, not a verdict that it is finished: P0 features sit at 92%, P2 at 56%.',
  },
  {
    slug: 'words', name: 'Oryn Words', group: 'layout', origin: 'forked',
    replaces: 'Microsoft Word', parity: 0,
    formats: ['.docx', '.odt', '.rtf', '.pdf'],
    summary: 'Styles, tracked changes, tables of contents, footnotes and mail merge.',
  },
  {
    slug: 'design', name: 'Oryn Design', group: 'layout', origin: 'forked',
    replaces: 'Adobe InDesign and Microsoft Publisher',
    parity: 0,
    formats: ['.idml', '.indd', '.pdf'],
    summary: 'Multi-page layout with master pages, threaded text frames and print-ready PDF/X.',
    formatNote: '.indd reads only — the format has no public specification.',
    note: 'Publisher was discontinued in October 2026 and Adobe never shipped a replacement for it. This is that gap.',
  },
  {
    slug: 'pdf', name: 'Oryn PDF', group: 'layout', origin: 'forked',
    replaces: 'Adobe Acrobat', parity: 0,
    formats: ['.pdf'],
    summary: 'Read, edit, annotate, sign, redact, merge and split; forms included.',
  },
  {
    slug: 'ui', name: 'Oryn Interface', group: 'layout', origin: 'forked',
    replaces: 'Figma', parity: 0,
    formats: ['.fig', '.penpot', '.sketch'],
    summary: 'Component-based interface design with auto layout, variants and prototyping.',
  },
  {
    slug: 'stencil', name: 'Oryn Stencil', group: 'layout', origin: 'forked',
    replaces: 'Cricut Design Space', parity: 0,
    formats: ['.svg', '.dxf'],
    summary: 'Prepare cut paths for plotters and craft cutters: offsets, weeding, nesting.',
  },

  // ---------- Motion ----------
  {
    slug: 'film', name: 'Oryn Film', group: 'motion', origin: 'forked',
    replaces: 'Adobe Premiere Pro', parity: 0,
    formats: ['.mp4', '.mov', '.mkv', '.prores'],
    summary: 'Multi-track non-linear editing with colour management and hardware encoding.',
  },
  {
    slug: 'effect', name: 'Oryn Effect', group: 'motion', origin: 'forked',
    replaces: 'Adobe After Effects', parity: 0,
    formats: ['.exr', '.mov', '.png'],
    summary: 'Node-based compositing, keyframed motion graphics, tracking and rotoscoping.',
  },
  {
    slug: 'anim', name: 'Oryn Anim', group: 'motion', origin: 'forked',
    replaces: 'Adobe Animate', parity: 0,
    formats: ['.svg', '.json', '.gif'],
    summary: 'Frame and tween animation for 2D rigs, with onion skinning and bone deformers.',
  },
  {
    slug: 'sound', name: 'Oryn Sound', group: 'motion', origin: 'forked',
    replaces: 'Adobe Audition', parity: 0,
    formats: ['.wav', '.flac', '.aiff'],
    summary: 'Waveform and multitrack editing, spectral repair, loudness normalisation.',
    note: 'Writes only lossless formats. Measured against a 12.000 s master, mp3 drifts 24 ms and m4a 10.7 ms per clip.',
  },
  {
    slug: 'loop', name: 'Oryn Loop', group: 'motion', origin: 'forked',
    replaces: 'Ableton Live', parity: 0,
    formats: ['.wav', '.mid'],
    summary: 'Pattern sequencing, sampling and mixing for music production.',
  },

  // ---------- Dimension ----------
  {
    slug: 'draft', name: 'Oryn Draft', group: 'dimension', origin: 'forked',
    replaces: 'AutoCAD', parity: 0,
    formats: ['.dxf', '.dwg', '.pdf'],
    summary: '2D drafting with layers, constraints, dimensioning and paper-space plotting.',
  },
  {
    slug: 'solid', name: 'Oryn Solid', group: 'dimension', origin: 'new',
    replaces: 'SolidWorks', parity: 0,
    formats: ['.step', '.iges', '.stl'],
    summary: 'Parametric history-based solid modelling, starting from the sketcher.',
    note: 'Assemblies and engineering drawings are deliberately out of the first release. FreeCAD has chased this target for twenty years.',
  },

  // ---------- Data ----------
  {
    slug: 'sheets', name: 'Oryn Sheets', group: 'data', origin: 'forked',
    replaces: 'Microsoft Excel', parity: 0,
    formats: ['.xlsx', '.csv', '.ods'],
    summary: 'Formulas, pivot tables, charts, named ranges and conditional formatting.',
  },
  {
    slug: 'base', name: 'Oryn Base', group: 'data', origin: 'new',
    replaces: 'Microsoft Access', parity: 0,
    formats: ['.accdb', '.mdb', '.sqlite'],
    summary: 'A relational database, a visual query builder, and form and report designers in one file.',
    formatNote: '.accdb reads; the ACE format is undocumented.',
    note: 'Nothing open source occupies this space. Access web databases were retired in 2018 and the desktop product has no successor.',
  },
  {
    slug: 'mail', name: 'Oryn Mail', group: 'data', origin: 'new',
    replaces: 'Microsoft Outlook', parity: 0,
    formats: ['.eml', '.mbox', '.pst', '.ics'],
    summary: 'Mail, calendar and contacts over IMAP, SMTP, JMAP, CalDAV and CardDAV.',
    formatNote: '.pst imports only.',
  },

  // ---------- System ----------
  {
    slug: 'hub', name: 'Oryn Hub', group: 'system', origin: 'new',
    replaces: 'Microsoft SharePoint', parity: 0,
    formats: ['WebDAV', 'S3'],
    summary: 'The launcher in a browser, plus storage, versions, sharing and permissions on a server you own.',
    note: 'Hub never renders anything. Every app already carries its own engine, so the app makes its own previews and Hub only stores them. That is what keeps Hub runnable on a five-dollar box.',
  },
  {
    slug: 'launcher', name: 'Oryn Launcher', group: 'system', origin: 'forked',
    replaces: 'Adobe Creative Cloud Desktop', parity: 0,
    formats: [],
    summary: 'Installs and updates apps, and shares fonts, themes and extensions between them.',
    note: 'Optional. Every app installs and runs without it.',
  },
  {
    slug: 'studio', name: 'Oryn Studio', group: 'system', origin: 'forked',
    replaces: 'ComfyUI', parity: 0,
    formats: ['.png', '.mp4'],
    summary: 'A generative image and video workspace that runs models you supply.',
    note: 'Bring your own key, or run models locally. No model reselling, ever.',
  },
  {
    slug: 'replica', name: 'Oryn Replica', group: 'system', origin: 'forked',
    replaces: null, parity: null,
    formats: [],
    summary: 'Study how a piece of software works, then have an agent build your own version and check it against the original.',
    note: 'The tool the suite was built with. It has no counterpart to measure against, so it carries no parity figure.',
  },
  {
    slug: 'automate', name: 'Oryn Automate', group: 'system', origin: 'forked',
    replaces: null, parity: null,
    formats: [],
    summary: 'Chains commands across apps, so a document becomes a deck becomes a narrated video without a person in the loop.',
    note: 'Every app exposes the same command grammar over a CLI and over MCP, which is what makes this possible.',
  },
];

export function parityState(app) {
  if (app.parity === null) return 'n/a';
  if (app.parity >= 90) return 'parity';
  if (app.parity > 0) return 'partial';
  return 'none';
}

// Hub is the server, not one of the applications, so it is excluded from the
// application counts while still appearing in the ledger.
const APPLICATIONS = APPS.filter((a) => a.slug !== 'hub');

export const COUNTS = {
  total: APPLICATIONS.length,
  forked: APPLICATIONS.filter((a) => a.origin === 'forked').length,
  fresh: APPLICATIONS.filter((a) => a.origin === 'new').length,
  atParity: APPLICATIONS.filter((a) => parityState(a) === 'parity').length,
};
