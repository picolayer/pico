// Exports every variant to PNG at app-icon sizes and draws the comparison sheet, with headless
// Chrome (so the result matches what a browser shows) at 1024, then `sips` for the smaller sizes.
//   bun scripts/render.mjs
import { readFileSync, writeFileSync, mkdirSync, rmSync } from 'fs';
import { execFileSync } from 'child_process';
import { fileURLToPath, pathToFileURL } from 'url';
import { tmpdir } from 'os';
import { join } from 'path';

const CHROME = process.env.CHROME ?? '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome';
const ROOT = fileURLToPath(new URL('..', import.meta.url));
const T = JSON.parse(readFileSync(join(ROOT, 'tokens.json')));
const TMP = join(tmpdir(), 'picolayer-icons');
mkdirSync(TMP, { recursive: true });
rmSync(join(ROOT, 'png'), { recursive: true, force: true });
mkdirSync(join(ROOT, 'png'), { recursive: true });

function shoot(html, out, w, h, transparent = false) {
  const page = join(TMP, 'page.html');
  writeFileSync(page, html);
  execFileSync(CHROME, [
    '--headless=new', '--disable-gpu', '--hide-scrollbars', '--force-device-scale-factor=1',
    '--virtual-time-budget=4000', `--window-size=${w},${h}`, `--screenshot=${out}`,
    ...(transparent ? ['--default-background-color=00000000'] : []),
    pathToFileURL(page).href,
  ], { stdio: 'ignore' });
}

export const VARIANTS = [
  { id: 'circle-current', name: 'Circle (today)', note: 'Pico\'s app icon as it ships' },
  { id: 'refined', name: 'Refined', note: 'The picolayer mark, flat teal' },
  { id: 'refined-3d', name: '3D refined', note: 'Bigger, spaced out, lit in 3D' },
  { id: 'circle-3d', name: '3D circle', note: 'A lit teal torus, Big Sur style' },
  { id: 'tile', name: 'Tile', note: 'Solid teal, the mark cut out' },
  { id: 'pixel', name: 'Pixel', note: 'The mark on a 32px grid' },
  { id: 'circle-pixel', name: 'Pixel circle', note: 'Today\'s circle on a 48px grid' },
];

// Two more rows, each next to the options above: the mark with only a little depth, after the Rex
// and Better Stack icons, and the tile with the mark in white, raised and bigger.
export const SUBTLE = [
  { id: 'soft', name: 'Soft', note: 'Soft gradient, faint edge light' },
  { id: 'soft-bevel', name: 'Soft bevel', note: 'A gentle bevel, faint teal glow' },
  { id: 'soft-deep', name: 'Soft, deep teal', note: 'On deep teal, shadow down-right' },
  { id: 'soft-mint', name: 'Soft mint', note: 'Pale mint mark, Rex style' },
];
export const TILES = [
  { id: 'tile-white', name: 'White tile', note: 'White mark, soft shadow, 66%' },
  { id: 'tile-white-raised', name: 'White tile, raised', note: 'A little bevel and lift, 66%' },
  { id: 'tile-white-deep', name: 'White tile, deeper', note: 'Teal deepens at the bottom, 66%' },
  { id: 'tile-white-large', name: 'White tile, large', note: 'Raised, 70% of the tile' },
];
const GROUPS = [
  { title: 'Options so far', items: VARIANTS },
  { title: 'Subtle 3D', items: SUBTLE },
  { title: 'White tile', items: TILES },
];
const ALL = GROUPS.flatMap((g) => g.items);

// macOS iconset sizes (16–1024) plus 180 for the iPhone home screen.
const SIZES = [1024, 512, 256, 180, 128, 64, 32, 16];
for (const v of [...ALL, { id: 'mark-refined', transparent: true }, { id: 'mark-refined-light', transparent: true }]) {
  const dir = join(ROOT, 'png', v.id);
  mkdirSync(dir, { recursive: true });
  const big = join(dir, `${v.id}-1024.png`);
  const src = pathToFileURL(join(ROOT, 'svg', v.id + '.svg')).href;
  shoot(`<html><body style="margin:0;background:transparent"><img src="${src}" width="1024" height="1024" style="display:block"></body></html>`,
    big, 1024, 1024, v.transparent);
  for (const size of SIZES.slice(1)) {
    execFileSync('sips', ['-z', String(size), String(size), big, '--out', join(dir, `${v.id}-${size}.png`)], { stdio: 'ignore' });
  }
}

// Comparison sheet: every variant large and small (Dock and menu bar sizes), on a dark band and a light band.
const N = T.neutral;
const src = (id) => pathToFileURL(join(ROOT, 'svg', id + '.svg')).href;
const radius = (px) => `${(px * 0.2237).toFixed(1)}px`; // the macOS / iOS squircle's corner, roughly
const smalls = (id) => [64, 32, 16].map((px) => `<img src="${src(id)}" width="${px}" height="${px}" style="border-radius:${radius(px)}">`).join('');
// Each group gets a dark band (with captions) and a light band; the letters run on across groups.
const band = (group, theme, start) => `
  <section class="${theme}">
    <div class="label">${group.title} · ${theme === 'dark' ? 'Dark' : 'Light'}</div>
    <div class="row">${group.items.map((v, i) => `
      <figure>
        <img class="big" src="${src(v.id)}" style="border-radius:${radius(240)}">
        <div class="smalls">${smalls(v.id)}</div>
        ${theme === 'dark' ? `<figcaption><span class="tag">${String.fromCharCode(97 + start + i)}</span><b>${v.name}</b><span class="note">${v.note}</span></figcaption>` : ''}
      </figure>`).join('')}
    </div>
  </section>`;
const COLS = Math.max(...GROUPS.map((g) => g.items.length));
const W = 64 * 2 + COLS * 240 + (COLS - 1) * 56, H = 90 + GROUPS.length * 870;
let start = 0;
const bands = GROUPS.map((g) => { const html = band(g, 'dark', start) + band(g, 'light', start); start += g.items.length; return html; }).join('');
shoot(`<!doctype html><html><head>
<link rel="preconnect" href="https://fonts.googleapis.com">
<link href="https://fonts.googleapis.com/css2?family=Inter:wght@400;500;600&family=JetBrains+Mono:wght@500&display=swap" rel="stylesheet">
<style>
  body { margin:0; width:${W}px; height:${H}px; background:#000; color:${N[100]};
         font-family: Inter, ui-sans-serif, system-ui, sans-serif; -webkit-font-smoothing: antialiased; }
  header { padding: 48px 64px 8px; display:flex; align-items:baseline; gap:16px; }
  h1 { margin:0; font-size: 28px; font-weight:${T.typography.headingWeight}; letter-spacing:${T.typography.headingTracking}em; }
  header span { color:${N[400]}; font-size: 16px; }
  header code { font-family: 'JetBrains Mono', ui-monospace, monospace; color:#00f0c8; font-size: 14px; }
  section { position:relative; padding: 36px 64px 32px; }
  section.dark { background:#000; }
  section.light { background:#f4f5f7; color:#1b1e23; }
  .label { position:absolute; top: 14px; left: 64px; font-family: 'JetBrains Mono', ui-monospace, monospace;
           font-size: 11px; letter-spacing: 0.1em; text-transform: uppercase; color:${N[500]}; }
  .row { display:flex; gap: 56px; }
  figure { margin:0; width: 240px; }
  .big { width:240px; height:240px; display:block; }
  .dark .big { box-shadow: 0 0 0 1px #1f2126; }
  .light .big { box-shadow: 0 1px 2px rgba(0,0,0,.08), 0 8px 24px -8px rgba(0,0,0,.18); }
  .smalls { margin-top: 20px; display:flex; align-items:center; gap: 18px; }
  .dark .smalls img { box-shadow: 0 0 0 1px #1f2126; }
  figcaption { margin-top: 18px; display:flex; flex-direction:column; gap:6px; }
  figcaption b { font-size: 20px; font-weight:600; letter-spacing:-0.01em; }
  .note { color:${N[400]}; font-size: 14px; }
  .tag { font-family: 'JetBrains Mono', ui-monospace, monospace; font-size: 12px; color:#00f0c8;
         text-transform: uppercase; letter-spacing: 0.08em; }
</style></head><body>
<header><h1>picolayer icon</h1><span>today's circle, six options, a subtle-3D row and a white-tile row · pico teal <code>#00F0C8</code> · 240 px large, then 64 (Dock), 32 and 16 px (menu bar, tabs)</span></header>
${bands}
</body></html>`, join(ROOT, 'comparison.png'), W, H);

rmSync(TMP, { recursive: true, force: true });
console.log('done');
