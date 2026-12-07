// Exports every option on the comparison sheets as a PNG for trying out as a profile picture, named
// by its number and what it is, in a folder per sheet (circle/, diamond/): 1024×1024 in the folder,
// 400×400 (X's profile picture size) in 400x400/, and x-preview.png, every option on that sheet
// cropped to a circle the way X shows avatars.
//   bun scripts/export.mjs ~/Downloads/picolayer-icons
// Every icon is a full-bleed square with its mark inside the circle X crops to (the biggest marks
// reach about 70% of the canvas across, the pixel circle's dim glow cells 80% at their corners, the
// circle 100%), so the files are the icons as they are.
import { mkdirSync, rmSync } from 'fs';
import { fileURLToPath, pathToFileURL } from 'url';
import { join, resolve } from 'path';
import { SHEETS } from './variants.mjs';
import { shoot, iconPage, TMP } from './chrome.mjs';

const ROOT = fileURLToPath(new URL('..', import.meta.url));
const OUT = resolve(process.argv[2] ?? 'picolayer-icons');
const svgOf = (v) => join(ROOT, 'svg', v.id + '.svg');
const name = (v) => `${v.tag}-${v.file}.png`;

for (const sheet of SHEETS) {
  const ALL = sheet.groups.flatMap((g) => g.items);
  const DIR = join(OUT, sheet.id);
  mkdirSync(join(DIR, '400x400'), { recursive: true });
  for (const v of ALL) {
    shoot(iconPage(svgOf(v), 1024), join(DIR, name(v)), 1024, 1024);
    shoot(iconPage(svgOf(v), 400), join(DIR, '400x400', name(v)), 400, 400);
  }

  // The preview: each option as X shows it, a large circle (the profile page) and a 48px one (the
  // timeline), on X's dark and light backgrounds, with its file name.
  const src = (v) => pathToFileURL(svgOf(v)).href;
  const COLS = 7, CELL = 300;
  const tile = (v) => `<figure><img src="${src(v)}" width="200" height="200"><div class="small"><img src="${src(v)}" width="48" height="48"><img src="${src(v)}" width="32" height="32"></div><figcaption>${name(v)}</figcaption></figure>`;
  const rows = Math.ceil(ALL.length / COLS);
  const W = COLS * CELL + 80, H = 2 * (rows * 300 + 36) + 54;
  shoot(`<!doctype html><html><head><style>
  body { margin:0; width:${W}px; font-family: -apple-system, system-ui, sans-serif; }
  h1 { margin:0; padding: 24px 40px 0; font-size: 18px; font-weight: 600; background:#000; color:#e7e9ea; }
  section { padding: 24px 40px 12px; display:grid; grid-template-columns: repeat(${COLS}, ${CELL}px); row-gap: 24px; }
  .dark { background:#000; color:#71767b; } .light { background:#fff; color:#536471; }
  figure { margin:0; display:flex; flex-direction:column; align-items:center; gap:12px; }
  img { border-radius:50%; display:block; }
  .small { display:flex; gap:12px; align-items:center; }
  figcaption { font-size: 11px; text-align:center; max-width: ${CELL - 20}px; overflow-wrap:anywhere; }
</style></head><body>
<h1>${sheet.title} as X avatars, cropped to a circle · dark and light</h1>
<section class="dark">${ALL.map(tile).join('')}</section>
<section class="light">${ALL.map(tile).join('')}</section>
</body></html>`, join(DIR, 'x-preview.png'), W, H);
  console.log(`${sheet.id}: ${ALL.length} options → ${DIR}`);
}

rmSync(TMP, { recursive: true, force: true });
