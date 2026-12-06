// Exports every variant to PNG (1024 and 512) and draws the comparison sheet,
// with headless Chrome so the result matches what a browser shows.
//   bun scripts/render.mjs
import { readFileSync, writeFileSync, mkdirSync, rmSync } from 'fs';
import { execFileSync } from 'child_process';
import { fileURLToPath } from 'url';
import { tmpdir } from 'os';
import { join } from 'path';

const CHROME = process.env.CHROME ?? '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome';
const ROOT = fileURLToPath(new URL('..', import.meta.url));
const T = JSON.parse(readFileSync(join(ROOT, 'tokens.json')));
const TMP = join(tmpdir(), 'picolayer-icons');
mkdirSync(TMP, { recursive: true });
mkdirSync(join(ROOT, 'png'), { recursive: true });

function shoot(html, out, w, h, transparent = false) {
  const page = join(TMP, 'page.html');
  writeFileSync(page, html);
  execFileSync(CHROME, [
    '--headless=new', '--disable-gpu', '--hide-scrollbars', '--force-device-scale-factor=1',
    '--virtual-time-budget=4000', `--window-size=${w},${h}`, `--screenshot=${out}`,
    ...(transparent ? ['--default-background-color=00000000'] : []),
    `file://${page}`,
  ], { stdio: 'ignore' });
}

export const VARIANTS = [
  { id: 'a-refined', name: 'Refined', note: 'Same mark, rounded tips, smoother curves' },
  { id: 'b-soft-depth', name: 'Soft depth', note: 'Lit from above, soft bevel and shadow' },
  { id: 'c-frosted-glass', name: 'Frosted glass', note: 'Translucent panes over brand light' },
  { id: 'd-porcelain', name: 'Porcelain', note: 'The light twin, for light pages' },
];

// PNG exports
for (const v of [...VARIANTS, { id: 'mark-refined', transparent: true }]) {
  for (const size of [1024, 512]) {
    const src = `file://${join(ROOT, 'svg', v.id + '.svg')}`;
    shoot(`<html><body style="margin:0;background:transparent"><img src="${src}" width="${size}" height="${size}" style="display:block"></body></html>`,
      join(ROOT, 'png', `${v.id}-${size}.png`), size, size, v.transparent);
  }
}

// Comparison sheet, in the design system's type and neutrals.
const N = T.neutral, B = T.brand;
const tiles = [
  { src: join(ROOT, 'originals', 'org-avatar-github.png'), name: 'Original', note: 'GitHub org avatar today' },
  ...VARIANTS.map((v) => ({ src: join(ROOT, 'svg', v.id + '.svg'), name: v.name, note: v.note })),
];
const tile = (t, i) => `
  <figure>
    <div class="big"><img src="file://${t.src}"></div>
    <figcaption><span class="tag">${i === 0 ? 'now' : String.fromCharCode(96 + i)}</span><b>${t.name}</b><span class="note">${t.note}</span></figcaption>
    <div class="small">
      <div class="on dark">${[64, 32, 20].map((s) => `<img src="file://${t.src}" width="${s}" height="${s}" style="border-radius:${Math.max(3, s * 0.15)}px">`).join('')}</div>
      <div class="on light">${[64, 32, 20].map((s) => `<img src="file://${t.src}" width="${s}" height="${s}" style="border-radius:${Math.max(3, s * 0.15)}px">`).join('')}</div>
    </div>
  </figure>`;
const W = 1880, H = 800;
shoot(`<!doctype html><html><head>
<link rel="preconnect" href="https://fonts.googleapis.com">
<link href="https://fonts.googleapis.com/css2?family=Inter:wght@400;500;600&family=JetBrains+Mono:wght@500&display=swap" rel="stylesheet">
<style>
  body { margin:0; width:${W}px; height:${H}px; background:${N[950]}; color:${N[100]};
         font-family: Inter, ui-sans-serif, system-ui, sans-serif; -webkit-font-smoothing: antialiased; }
  header { padding: 56px 64px 0; display:flex; align-items:baseline; gap:16px; }
  h1 { margin:0; font-size: 28px; font-weight:${T.typography.headingWeight}; letter-spacing:${T.typography.headingTracking}em; }
  header span { color:${N[400]}; font-size: 16px; }
  main { display:flex; gap:32px; padding: 40px 64px; }
  figure { margin:0; width:326px; }
  .big { width:326px; height:326px; }
  .big img { width:100%; height:100%; border-radius: 22%; display:block;
             box-shadow: 0 0 0 1px ${N[800]}; }
  figcaption { margin-top: 22px; display:flex; flex-direction:column; gap:6px; }
  figcaption b { font-size: 20px; font-weight:600; letter-spacing:-0.01em; }
  .note { color:${N[400]}; font-size: 15px; }
  .tag { font-family: 'JetBrains Mono', ui-monospace, monospace; font-size: 12px; color:${B[400]};
         text-transform: uppercase; letter-spacing: 0.08em; }
  .small { margin-top: 20px; display:flex; flex-direction:column; gap:8px; }
  .on { display:flex; align-items:center; gap:14px; padding: 12px 14px; border-radius: 12px; }
  .dark { background:#0d1117; box-shadow: inset 0 0 0 1px ${N[800]}; }
  .light { background:#ffffff; }
</style></head><body>
<header><h1>picolayer icon explorations</h1><span>original vs four variants · small sizes on GitHub dark and light</span></header>
<main>${tiles.map(tile).join('')}</main>
</body></html>`, join(ROOT, 'comparison.png'), W, H);

rmSync(TMP, { recursive: true, force: true });
console.log('done');
