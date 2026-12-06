// Builds the icon variants as SVG from the refined geometry (geometry.mjs), in pico's teal.
//   bun scripts/build.mjs   →  ../svg/*.svg
import { readFileSync, writeFileSync, mkdirSync } from 'fs';
import { markPath, petalPolygons, starPath, markExtent } from './geometry.mjs';

const T = JSON.parse(readFileSync(new URL('../tokens.json', import.meta.url)));
const B = T.brand, N = T.neutral;
const OUT = new URL('../svg/', import.meta.url);
mkdirSync(OUT, { recursive: true });

// pico's teal, exactly as the apps ship it: `--accent` in ui/src/app.css and the iPhone's
// AccentColor. TEAL is the dark theme's (and the icon's); TEAL_LIGHT is the light theme's.
export const TEAL = '#00f0c8';
export const TEAL_LIGHT = '#0e9682';
// Brand-tinted near-black from the design system (teal-tinted neutral 950).
const INK = N[950];

// The mark sits at 57% of the canvas, so it has room inside any rounded mask.
const SIZE = 1024, C = 512;
const s = (SIZE * 0.57) / markExtent();
const at = (dy = 0, k = 1) => ({ cx: C, cy: C + dy, s: s * k });
const mark = (dy = 0, k = 1) => markPath(at(dy, k));

const svg = (title, defs, body) => `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${SIZE} ${SIZE}" width="${SIZE}" height="${SIZE}">
  <title>${title}</title>${defs ? `\n  <defs>\n    ${defs}\n  </defs>` : ''}
  ${body}
</svg>
`;
const bg = (fill) => `<rect width="${SIZE}" height="${SIZE}" fill="${fill}"/>`;

const files = {};

// The refined mark alone, transparent, for reuse anywhere: teal for dark, the light theme's teal for light.
files['mark-refined.svg'] = svg('picolayer mark, refined', '', `<path d="${mark()}" fill="${TEAL}"/>`);
files['mark-refined-light.svg'] = svg('picolayer mark, refined, for light backgrounds', '', `<path d="${mark()}" fill="${TEAL_LIGHT}"/>`);

// (a) Refined: the same mark, rounded tips and smoother curves, flat teal on near-black.
files['a-refined.svg'] = svg('picolayer: refined', '', `${bg(INK)}
  <path d="${mark()}" fill="${TEAL}"/>`);

// (b) Layers: picolayer, literally. Three sheets of the mark stacked downwards, each cut out of
// the one below by a hairline of background, so they read as layers rather than an extrusion.
// After Cursor's 2.5D cube and Raycast's keycap: depth from flat planes, no gradients.
{
  const L = 34; // step between sheets
  const sheets = [
    { dy: L, fill: B[800] },
    { dy: 0, fill: B[500] },
    { dy: -L, fill: TEAL },
  ];
  files['b-layers.svg'] = svg('picolayer: layers', '', `${bg(INK)}
  ${sheets.map((l) => `<path d="${mark(l.dy, 0.94)}" fill="${l.fill}" stroke="${INK}" stroke-width="14" stroke-linejoin="round" paint-order="stroke"/>`).join('\n  ')}`);
}

// (c) Spark: the four-point star the petals leave between them becomes the mark, lit in teal;
// the petals drop out. Its points run out to where the gaps between the petals end. After Claude's spark and Gemini's rounded four-point spark.
{
  const k = 1.1; // the star alone is lighter than the mark, so it is drawn a little larger
  files['c-spark.svg'] = svg('picolayer: spark',
    `<radialGradient id="glow" cx="0.5" cy="0.5" r="0.5">
      <stop offset="0" stop-color="${TEAL}" stop-opacity="0.28"/>
      <stop offset="1" stop-color="${TEAL}" stop-opacity="0"/>
    </radialGradient>`,
    `${bg(INK)}
  <circle cx="${C}" cy="${C}" r="340" fill="url(#glow)"/>
  <path d="${starPath(at(0, k))}" fill="${TEAL}" stroke="${TEAL}" stroke-width="8" stroke-linejoin="round"/>`);
}

// (d) Tile: the colours flipped, a solid teal tile with the mark cut out in near-black.
// After Perplexity's turquoise tile and ChatGPT's single-colour mark: one colour you can spot
// in a Dock or a tab bar from across the room.
files['d-tile.svg'] = svg('picolayer: tile',
  `<linearGradient id="face" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0" stop-color="${TEAL}"/>
      <stop offset="1" stop-color="${B[300]}"/>
    </linearGradient>`,
  `${bg('url(#face)')}
  <path d="${mark()}" fill="${INK}"/>`);

// (e) Pixel: the mark sampled onto a coarse grid, teal stepping down row by row.
// After Mistral's pixel M and its gradient rows: the 45° edges become clean staircases.
{
  // 32px cells, offset half a cell so a column and a row run down the centre: the star's narrow
  // rays then fall inside one cell each and stay open, instead of straddling two and filling in.
  const cell = 32, x0 = SIZE / 2 - cell / 2 - Math.ceil((SIZE / 2 - cell / 2) / cell) * cell;
  const polys = petalPolygons(at());
  const inside = (x, y) => polys.some((poly) => {
    let hit = false;
    for (let i = 0, j = poly.length - 1; i < poly.length; j = i++) {
      const [xi, yi] = poly[i], [xj, yj] = poly[j];
      if ((yi > y) !== (yj > y) && x < ((xj - xi) * (y - yi)) / (yj - yi) + xi) hit = !hit;
    }
    return hit;
  });
  const rows = [];
  const n = Math.ceil((SIZE - x0) / cell), sub = 4;
  for (let r = 0; r < n; r++) {
    const cells = [];
    for (let c = 0; c < n; c++) {
      let cov = 0;
      for (let i = 0; i < sub; i++) for (let j = 0; j < sub; j++) {
        if (inside(x0 + c * cell + ((i + 0.5) * cell) / sub, x0 + r * cell + ((j + 0.5) * cell) / sub)) cov++;
      }
      if (cov / (sub * sub) >= 0.5) cells.push(c);
    }
    if (cells.length) rows.push({ r, cells });
  }
  const r0 = rows[0].r, r1 = rows[rows.length - 1].r;
  const ramp = [TEAL, B[300], B[400], B[500]];
  const colour = (r) => ramp[Math.min(ramp.length - 1, Math.floor(((r - r0) / (r1 - r0 + 1)) * ramp.length))];
  const rects = rows.flatMap(({ r, cells }) => {
    // one rect per run of cells
    const runs = [];
    for (const c of cells) {
      const last = runs[runs.length - 1];
      if (last && last[1] === c - 1) last[1] = c; else runs.push([c, c]);
    }
    return runs.map(([a, b]) => `<rect x="${x0 + a * cell}" y="${x0 + r * cell}" width="${(b - a + 1) * cell}" height="${cell}" fill="${colour(r)}"/>`);
  });
  files['e-pixel.svg'] = svg('picolayer: pixel', '', `${bg(INK)}
  <g shape-rendering="crispEdges">
    ${rects.join('\n    ')}
  </g>`);
}

for (const [name, body] of Object.entries(files)) writeFileSync(new URL(name, OUT), body);
console.log(Object.keys(files).join('\n'));
