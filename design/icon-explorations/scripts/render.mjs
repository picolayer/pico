// Exports every variant to PNG at app-icon sizes and draws the two comparison sheets (circle.png and
// diamond.png), with headless Chrome (so the result matches what a browser shows) at 1024, then
// `sips` for the smaller sizes.
//   bun scripts/render.mjs
import { readFileSync, mkdirSync, rmSync } from 'fs';
import { execFileSync } from 'child_process';
import { fileURLToPath, pathToFileURL } from 'url';
import { join } from 'path';
import { SHEETS, ALL } from './variants.mjs';
import { shoot, iconPage, TMP } from './chrome.mjs';

const ROOT = fileURLToPath(new URL('..', import.meta.url));
const T = JSON.parse(readFileSync(join(ROOT, 'tokens.json')));
rmSync(join(ROOT, 'png'), { recursive: true, force: true });
mkdirSync(join(ROOT, 'png'), { recursive: true });

// macOS iconset sizes (16–1024) plus 180 for the iPhone home screen.
const SIZES = [1024, 512, 256, 180, 128, 64, 32, 16];
for (const v of [...ALL, { id: 'mark-refined', transparent: true }, { id: 'mark-refined-light', transparent: true }]) {
  const dir = join(ROOT, 'png', v.id);
  mkdirSync(dir, { recursive: true });
  const big = join(dir, `${v.id}-1024.png`);
  shoot(iconPage(join(ROOT, 'svg', v.id + '.svg'), 1024), big, 1024, 1024, v.transparent);
  for (const size of SIZES.slice(1)) {
    execFileSync('sips', ['-z', String(size), String(size), big, '--out', join(dir, `${v.id}-${size}.png`)], { stdio: 'ignore' });
  }
}

// The comparison sheets: every variant large and small (Dock and menu bar sizes), on a dark band and a light band.
const N = T.neutral;
const src = (id) => pathToFileURL(join(ROOT, 'svg', id + '.svg')).href;
const radius = (px) => `${(px * 0.2237).toFixed(1)}px`; // the macOS / iOS squircle's corner, roughly
// 64 (Dock), 32 and 16 (menu bar, tabs) under the squircle, then 48 in a circle, as X shows an avatar in the timeline.
const smalls = (id) => [64, 32, 16].map((px) => `<img src="${src(id)}" width="${px}" height="${px}" style="border-radius:${radius(px)}">`).join('')
  + `<img class="x" src="${src(id)}" width="48" height="48" style="border-radius:50%">`;
// Each group gets a dark band (with captions) and a light band; the numbers run on across groups.
const band = (group, theme) => `
  <section class="${theme}">
    <div class="label">${group.title} · ${theme === 'dark' ? 'Dark' : 'Light'}</div>
    <div class="row">${group.items.map((v) => `
      <figure>
        <img class="big" src="${src(v.id)}" style="border-radius:${radius(240)}">
        <div class="smalls">${smalls(v.id)}</div>
        ${theme === 'dark' ? `<figcaption><span class="tag">${v.tag}</span><b>${v.name}</b><span class="note">${v.note}</span></figcaption>` : ''}
      </figure>`).join('')}
    </div>
  </section>`;
// One sheet: its title, then a dark and a light band per group.
function sheetPage(sheet) {
  const GROUPS = sheet.groups;
  const COLS = Math.max(...GROUPS.map((g) => g.items.length));
  const W = 64 * 2 + COLS * 240 + (COLS - 1) * 56, H = 90 + GROUPS.length * 870;
  const bands = GROUPS.map((g) => band(g, 'dark') + band(g, 'light')).join('');
  return { W, H, html: `<!doctype html><html><head>
<link rel="preconnect" href="https://fonts.googleapis.com">
<link href="https://fonts.googleapis.com/css2?family=Inter:wght@400;500;600&family=JetBrains+Mono:wght@500&display=swap" rel="stylesheet">
<style>
  body { margin:0; width:${W}px; height:${H}px; background:#000; color:${N[100]};
         font-family: Inter, ui-sans-serif, system-ui, sans-serif; -webkit-font-smoothing: antialiased; }
  header { padding: 48px 64px 8px; display:flex; flex-wrap:wrap; align-items:baseline; column-gap:16px; row-gap:8px; }
  h1 { margin:0; white-space:nowrap; font-size: 28px; font-weight:${T.typography.headingWeight}; letter-spacing:${T.typography.headingTracking}em; }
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
  .smalls img.x { margin-left: 14px; }
  figcaption { margin-top: 18px; display:flex; flex-direction:column; gap:6px; }
  figcaption b { font-size: 20px; font-weight:600; letter-spacing:-0.01em; }
  .note { color:${N[400]}; font-size: 14px; }
  .tag { font-family: 'JetBrains Mono', ui-monospace, monospace; font-size: 12px; color:#00f0c8;
         text-transform: uppercase; letter-spacing: 0.08em; }
</style></head><body>
<header><h1>${sheet.title}</h1><span>${sheet.blurb} · pico teal <code>#00F0C8</code> · 240 px, then 64 (Dock), 32 and 16 px (menu bar, tabs), and 48 px in a circle (X)</span></header>
${bands}
</body></html>` };
}
for (const sheet of SHEETS) {
  const { html, W, H } = sheetPage(sheet);
  shoot(html, join(ROOT, `${sheet.id}.png`), W, H);
}


rmSync(TMP, { recursive: true, force: true });
console.log('done');
