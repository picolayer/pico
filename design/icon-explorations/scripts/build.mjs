// Builds the icon variants as SVG from the refined geometry (geometry.mjs), in pico's teal.
//   bun scripts/build.mjs   →  ../svg/*.svg
import { readFileSync, writeFileSync, mkdirSync } from 'fs';
import { markPath, petalPolygons, markExtent } from './geometry.mjs';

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

// Refined: the same mark, rounded tips and smoother curves, flat teal on near-black.
files['refined.svg'] = svg('picolayer: refined', '', `${bg(INK)}
  <path d="${mark()}" fill="${TEAL}"/>`);

// Tile: the colours flipped, a solid teal tile with the mark cut out in near-black.
// After Perplexity's turquoise tile and ChatGPT's single-colour mark: one colour you can spot
// in a Dock or a tab bar from across the room.
files['tile.svg'] = svg('picolayer: tile',
  `<linearGradient id="face" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0" stop-color="${TEAL}"/>
      <stop offset="1" stop-color="${B[300]}"/>
    </linearGradient>`,
  `${bg('url(#face)')}
  <path d="${mark()}" fill="${INK}"/>`);

// Pixel grids for the pixel mark and the pixel circle, each with its own cell size. The grid is
// offset half a cell so a column and a row run down the centre: the star's narrow rays then fall
// inside one cell each and stay open, instead of straddling two and filling in, and a circle comes
// out symmetric.
function grid(CELL) {
  const X0 = SIZE / 2 - CELL / 2 - Math.ceil((SIZE / 2 - CELL / 2) / CELL) * CELL;
  const GRID = Math.ceil((SIZE - X0) / CELL);
  // The cells at least half covered by the shape, by 4×4 supersampling, as rows of column indices.
  const pixelate = (inside) => {
    const rows = [], sub = 4;
    for (let r = 0; r < GRID; r++) {
      const cells = [];
      for (let c = 0; c < GRID; c++) {
        let cov = 0;
        for (let i = 0; i < sub; i++) for (let j = 0; j < sub; j++) {
          if (inside(X0 + c * CELL + ((i + 0.5) * CELL) / sub, X0 + r * CELL + ((j + 0.5) * CELL) / sub)) cov++;
        }
        if (cov / (sub * sub) >= 0.5) cells.push(c);
      }
      if (cells.length) rows.push({ r, cells });
    }
    return rows;
  };
  // One rect per run of cells in a row, coloured by row.
  const rectsOf = (rows, colour, extra = '') => rows.flatMap(({ r, cells }) => {
    const runs = [];
    for (const c of cells) {
      const last = runs[runs.length - 1];
      if (last && last[1] === c - 1) last[1] = c; else runs.push([c, c]);
    }
    return runs.map(([a, b]) => `<rect x="${X0 + a * CELL}" y="${X0 + r * CELL}" width="${(b - a + 1) * CELL}" height="${CELL}" fill="${colour(r)}"${extra}/>`);
  });
  // The same cells as one path, their outline as a single shape, for the bevelled variants.
  const pathOf = (rows) => rows.map(({ r, cells }) => cells.map((c) => `M${X0 + c * CELL} ${X0 + r * CELL}h${CELL}v${CELL}h-${CELL}z`).join('')).join('');
  return { X0, GRID, CELL, pixelate, rectsOf, pathOf };
}
// Teal stepping down row by row over the shape's rows, as in Mistral's gradient rows.
const RAMP = [TEAL, B[300], B[400], B[500]];
const rowRamp = (rows) => {
  const r0 = rows[0].r, r1 = rows[rows.length - 1].r;
  return (r) => RAMP[Math.max(0, Math.min(RAMP.length - 1, Math.floor(((r - r0) / (r1 - r0 + 1)) * RAMP.length)))];
};

// Pixel: the mark sampled onto a coarse grid, teal stepping down row by row.
// After Mistral's pixel M and its gradient rows: the 45° edges become clean staircases.
// pixelMark() samples the mark at a given cell size and fill of the canvas.
function pixelMark(CELL, fill) {
  const g = grid(CELL);
  const polys = petalPolygons({ cx: C, cy: C, s: (SIZE * fill) / markExtent() });
  const rows = g.pixelate((x, y) => polys.some((poly) => {
    let hit = false;
    for (let i = 0, j = poly.length - 1; i < poly.length; j = i++) {
      const [xi, yi] = poly[i], [xj, yj] = poly[j];
      if ((yi > y) !== (yj > y) && x < ((xj - xi) * (y - yi)) / (yj - yi) + xi) hit = !hit;
    }
    return hit;
  }));
  return { ...g, rows };
}
{
  const { rows, rectsOf } = pixelMark(32, 0.57);
  files['pixel.svg'] = svg('picolayer: pixel', '', `${bg(INK)}
  <g shape-rendering="crispEdges">
    ${rectsOf(rows, rowRamp(rows)).join('\n    ')}
  </g>`);
}

// Pixel, large: the same mark bigger, 68% of the canvas instead of 57%, on 36px cells instead of
// 32, so it reads as the same design scaled up (about as many cells across, each a little bigger).
// The bevelled and white pixel variants below use it.
const PIXEL_LARGE = pixelMark(36, 0.68);
{
  const { rows, rectsOf } = PIXEL_LARGE;
  files['pixel-large.svg'] = svg('picolayer: pixel, large', '', `${bg(INK)}
  <g shape-rendering="crispEdges">
    ${rectsOf(rows, rowRamp(rows)).join('\n    ')}
  </g>`);
}

// The circle: Pico's app icon as it ships today (ui/src-tauri/icons/icon.svg), black with the neon
// ring by the prompt. The shipped file draws its own rounded face on macOS's 824 grid; here it is
// scaled to full bleed, as the iPhone's icon is (phone/scripts/icon.swift), so it sits under the
// same mask as the others.
const K = SIZE / 824;
const RING = { r: 210 * K, w: 92 * K };
const ring = (r, w, attrs) => `<circle cx="${C}" cy="${C}" r="${r.toFixed(1)}" fill="none" stroke-width="${w.toFixed(1)}" ${attrs}/>`;
files['circle-current.svg'] = svg('Pico: the circle, as it ships today',
  `<linearGradient id="face" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0" stop-color="#15161b"/>
      <stop offset="0.5" stop-color="#060607"/>
      <stop offset="1" stop-color="#000000"/>
    </linearGradient>
    <filter id="glow" x="-50%" y="-50%" width="200%" height="200%">
      <feGaussianBlur stdDeviation="${(22 * K).toFixed(1)}"/>
    </filter>`,
  `${bg('url(#face)')}
  ${ring(RING.r, RING.w, `stroke="${TEAL}" opacity="0.55" filter="url(#glow)"`)}
  ${ring(RING.r, RING.w, `stroke="${TEAL}"`)}`);

// 3D circle: the ring as a solid teal torus, the way macOS and iOS icons have looked since Big Sur.
// Lit from above: a lighter top, a darker underside, rounded shading across the tube, one soft
// specular streak on the upper left, and a shadow it casts on a near-black face (darker than
// today's circle at the top, the same black at the bottom), so the teal carries all the light.
{
  const r = RING.r, w = RING.w * 1.08, rin = r - w / 2, rout = r + w / 2;
  const f = (x) => (x / rout).toFixed(3);
  // An arc of the ring between two angles (degrees, clockwise from 3 o'clock, y down).
  const arc = (rad, a0, a1) => {
    const p = (a) => [C + rad * Math.cos((a * Math.PI) / 180), C + rad * Math.sin((a * Math.PI) / 180)].map((v) => v.toFixed(1));
    const [x0, y0] = p(a0), [x1, y1] = p(a1);
    return `M${x0} ${y0} A${rad.toFixed(1)} ${rad.toFixed(1)} 0 0 1 ${x1} ${y1}`;
  };
  files['circle-3d.svg'] = svg('Pico: the circle, in 3D',
    `<linearGradient id="face" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0" stop-color="#0a0d0c"/>
      <stop offset="0.55" stop-color="#030504"/>
      <stop offset="1" stop-color="#000000"/>
    </linearGradient>
    <radialGradient id="sheen" cx="0.5" cy="0" r="0.75">
      <stop offset="0" stop-color="#ffffff" stop-opacity="0.04"/>
      <stop offset="1" stop-color="#ffffff" stop-opacity="0"/>
    </radialGradient>
    <linearGradient id="body" gradientUnits="userSpaceOnUse" x1="0" y1="${C - rout}" x2="0" y2="${C + rout}">
      <stop offset="0" stop-color="#8affea"/>
      <stop offset="0.3" stop-color="${TEAL}"/>
      <stop offset="0.7" stop-color="${B[400]}"/>
      <stop offset="1" stop-color="${B[700]}"/>
    </linearGradient>
    <radialGradient id="tube" gradientUnits="userSpaceOnUse" cx="${C}" cy="${C}" r="${rout.toFixed(1)}">
      <stop offset="${f(rin)}" stop-color="#002a22" stop-opacity="0.55"/>
      <stop offset="${f(rin + w * 0.22)}" stop-color="#002a22" stop-opacity="0"/>
      <stop offset="${f(r + w * 0.05)}" stop-color="#ffffff" stop-opacity="0.10"/>
      <stop offset="${f(rout - w * 0.22)}" stop-color="#002a22" stop-opacity="0"/>
      <stop offset="1" stop-color="#002a22" stop-opacity="0.6"/>
    </radialGradient>
    <linearGradient id="streak" gradientUnits="userSpaceOnUse" x1="${C - r}" y1="${C}" x2="${C}" y2="${C - r}">
      <stop offset="0" stop-color="#ffffff" stop-opacity="0"/>
      <stop offset="0.5" stop-color="#ffffff" stop-opacity="0.85"/>
      <stop offset="1" stop-color="#ffffff" stop-opacity="0"/>
    </linearGradient>
    <filter id="shadow" x="-50%" y="-50%" width="200%" height="200%"><feGaussianBlur stdDeviation="26"/></filter>
    <filter id="contact" x="-50%" y="-50%" width="200%" height="200%"><feGaussianBlur stdDeviation="8"/></filter>
    <filter id="cast" x="-50%" y="-50%" width="200%" height="200%"><feGaussianBlur stdDeviation="48"/></filter>
    <filter id="soft" x="-50%" y="-50%" width="200%" height="200%"><feGaussianBlur stdDeviation="7"/></filter>`,
    `${bg('url(#face)')}
  ${bg('url(#sheen)')}
  ${ring(r, w, `stroke="${TEAL}" opacity="0.22" filter="url(#cast)"`)}
  <g transform="translate(0 34)">${ring(r, w, `stroke="#000" opacity="0.65" filter="url(#shadow)"`)}</g>
  <g transform="translate(0 12)">${ring(r, w * 0.96, `stroke="#000" opacity="0.5" filter="url(#contact)"`)}</g>
  ${ring(r, w, `stroke="url(#body)"`)}
  ${ring(r, w, `stroke="url(#tube)"`)}
  <path d="${arc(r - w * 0.12, 192, 262)}" fill="none" stroke="url(#streak)" stroke-width="${(w * 0.2).toFixed(1)}" stroke-linecap="round" filter="url(#soft)"/>
  <path d="${arc(rout - 3, 20, 110)}" fill="none" stroke="#b4fff0" stroke-opacity="0.18" stroke-width="4" filter="url(#contact)"/>`);
}

// 3D refined: the refined mark, larger (64% of the canvas instead of 57%) and its petals pushed out
// from the centre (D 340 instead of 317), so the gaps and the star between them open up, then lit
// the way the 3D circle is: the same near-black face and sheen, the same top-to-bottom teal body,
// the faint teal light spilling around it and the same two shadows under it. Each petal is shaded
// as a rounded, raised piece: darker towards its edges and lighter along its middle (the circle's
// tube shading), a soft highlight on its upper-left slopes (the circle's streak), and a thin rim of
// reflected light along its lower-right edge. 64% leaves about 18% of the canvas clear on every
// side, inside the macOS / iOS icon grid's safe area once the squircle mask is applied.
{
  const G = { D: 340 };
  const FILL = 0.64;
  const k3 = (SIZE * FILL) / markExtent(G);
  // The shadows and glow were tuned at 76%; they shrink with the mark so the depth reads the same.
  const z = FILL / 0.76, px = (v) => (v * z).toFixed(1);
  const d3 = markPath({ cx: C, cy: C, s: k3, ...G });
  const half = (markExtent(G) * k3) / 2, top = C - half, bot = C + half;
  // The rim and highlight widths follow the petal's size, so they read the same at any scale.
  const w = 500 * k3 * 0.2; // about the width of a petal at its middle
  files['refined-3d.svg'] = svg('picolayer: refined, in 3D',
    `<linearGradient id="face" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0" stop-color="#0a0d0c"/>
      <stop offset="0.55" stop-color="#030504"/>
      <stop offset="1" stop-color="#000000"/>
    </linearGradient>
    <radialGradient id="sheen" cx="0.5" cy="0" r="0.75">
      <stop offset="0" stop-color="#ffffff" stop-opacity="0.04"/>
      <stop offset="1" stop-color="#ffffff" stop-opacity="0"/>
    </radialGradient>
    <linearGradient id="body" gradientUnits="userSpaceOnUse" x1="0" y1="${top.toFixed(1)}" x2="0" y2="${bot.toFixed(1)}">
      <stop offset="0" stop-color="#8affea"/>
      <stop offset="0.3" stop-color="${TEAL}"/>
      <stop offset="0.7" stop-color="${B[400]}"/>
      <stop offset="1" stop-color="${B[700]}"/>
    </linearGradient>
    <filter id="shadow" x="-50%" y="-50%" width="200%" height="200%"><feGaussianBlur stdDeviation="${px(26)}"/></filter>
    <filter id="contact" x="-50%" y="-50%" width="200%" height="200%"><feGaussianBlur stdDeviation="${px(8)}"/></filter>
    <filter id="cast" x="-50%" y="-50%" width="200%" height="200%"><feGaussianBlur stdDeviation="${px(48)}"/></filter>
    <filter id="tube" x="-10%" y="-10%" width="120%" height="120%">
      <feGaussianBlur in="SourceAlpha" stdDeviation="${(w * 0.42).toFixed(1)}" result="b"/>
      <feComposite in="SourceAlpha" in2="b" operator="out" result="edge"/>
      <feFlood flood-color="#002a22" flood-opacity="0.6"/>
      <feComposite in2="edge" operator="in" result="dark"/>
      <feGaussianBlur in="SourceAlpha" stdDeviation="${(w * 0.45).toFixed(1)}" result="bb"/>
      <feComponentTransfer in="bb" result="mid"><feFuncA type="table" tableValues="0 0 0 0.06"/></feComponentTransfer>
      <feFlood flood-color="#ffffff"/>
      <feComposite in2="mid" operator="in" result="light"/>
      <feMerge><feMergeNode in="dark"/><feMergeNode in="light"/></feMerge>
      <feComposite in2="SourceAlpha" operator="in"/>
    </filter>
    <filter id="streak" x="-10%" y="-10%" width="120%" height="120%">
      <feGaussianBlur in="SourceAlpha" stdDeviation="${(w * 0.16).toFixed(1)}" result="b"/>
      <feSpecularLighting in="b" surfaceScale="${(w * 0.12).toFixed(1)}" specularConstant="1.1" specularExponent="36" lighting-color="#ffffff" result="spec">
        <feDistantLight azimuth="225" elevation="30"/>
      </feSpecularLighting>
      <feComposite in="spec" in2="SourceAlpha" operator="in" result="s"/>
      <feGaussianBlur in="s" stdDeviation="${px(3)}"/>
      <feComponentTransfer><feFuncA type="linear" slope="0.8"/></feComponentTransfer>
    </filter>
    <filter id="rim" x="-10%" y="-10%" width="120%" height="120%">
      <feOffset in="SourceAlpha" dx="-${px(4)}" dy="-${px(4)}" result="o"/>
      <feComposite in="SourceAlpha" in2="o" operator="out" result="r"/>
      <feFlood flood-color="#b4fff0" flood-opacity="0.35"/>
      <feComposite in2="r" operator="in"/>
      <feGaussianBlur stdDeviation="${px(1.5)}"/>
      <feComposite in2="SourceAlpha" operator="in"/>
    </filter>`,
    `${bg('url(#face)')}
  ${bg('url(#sheen)')}
  <path d="${d3}" fill="${TEAL}" opacity="0.22" filter="url(#cast)"/>
  <path d="${d3}" fill="#000" opacity="0.65" filter="url(#shadow)" transform="translate(0 ${px(34)})"/>
  <path d="${d3}" fill="#000" opacity="0.5" filter="url(#contact)" transform="translate(0 ${px(12)})"/>
  <path d="${d3}" fill="url(#body)"/>
  <path d="${d3}" fill="#000" filter="url(#tube)"/>
  <path d="${d3}" fill="#000" filter="url(#streak)"/>
  <path d="${d3}" fill="#000" filter="url(#rim)"/>`);
}

let PIXEL_CIRCLE;
// Pixel circle: the circle on a grid 1.5× as coarse as the pixel mark's (48px cells, about 21 across),
// with a dim ring of cells around its outside for its glow. The teal steps down a little on every
// row, a finer gradient than the pixel mark's.
{
  const CELL = 48, { X0, GRID, pixelate, rectsOf, pathOf } = grid(CELL);
  // The shipped ring runs from 204 to 318px. On this grid that leaves a notch at each of the hole's
  // four points, so the inner edge is moved in to 190 (and the outer to 310): the ring then comes
  // out three cells thick all round, a round outline with no notches or lone cells. (64px cells were
  // tried too: the ring then reads as a rounded square.)
  const RIN = 190, ROUT = 310;
  const rows = pixelate((x, y) => { const d = Math.hypot(x - C, y - C); return d >= RIN && d <= ROUT; });
  const solid = new Set(rows.flatMap(({ r: row, cells }) => cells.map((c) => `${row},${c}`)));
  // The glow: every empty cell outside the ring that touches it, sides or corners. Inside, cells
  // this big would fill most of the hole, so it stays dark.
  const halo = [];
  for (let row = 0; row < GRID; row++) {
    const cells = [];
    for (let c = 0; c < GRID; c++) {
      if (solid.has(`${row},${c}`)) continue;
      if (Math.hypot(X0 + (c + 0.5) * CELL - C, X0 + (row + 0.5) * CELL - C) < (RIN + ROUT) / 2) continue;
      let near = false;
      for (let dr = -1; dr <= 1 && !near; dr++) for (let dc = -1; dc <= 1; dc++) if (solid.has(`${row + dr},${c + dc}`)) { near = true; break; }
      if (near) cells.push(c);
    }
    if (cells.length) halo.push({ r: row, cells });
  }
  const r0 = rows[0].r, r1 = rows[rows.length - 1].r;
  const mix = (a, b, t) => '#' + [1, 3, 5].map((i) => Math.round(parseInt(a.slice(i, i + 2), 16) * (1 - t) + parseInt(b.slice(i, i + 2), 16) * t).toString(16).padStart(2, '0')).join('');
  const colour = (row) => mix(TEAL, B[500], Math.max(0, Math.min(1, (row - r0) / (r1 - r0))));
  PIXEL_CIRCLE = { rows, halo, colour, rectsOf, pathOf };
  files['circle-pixel.svg'] = svg('Pico: the circle, in pixels', '', `${bg(INK)}
  <g shape-rendering="crispEdges">
    ${rectsOf(halo, colour, ' opacity="0.2"').join('\n    ')}
    ${rectsOf(rows, colour).join('\n    ')}
  </g>`);
}

// ── Subtle 3D and white tile rows ────────────────────────────────────────────────────────────────
// Much less depth than the 3D refined mark: a soft gradient on the mark, a gentle bevel (a faint
// light along the edges that face up, a faint shade along the edges that face down), and a soft
// shadow under it. After the Rex app icon (a pale mark with a soft gradient and a soft shadow on a
// gradient face) and the Better Stack iPhone icon (flat white shapes on a flat colour, a soft shadow
// down and to the right, a hint of a bevel). Flat-ish, no gloss, no specular streak.
//
// raised() draws one mark: its shadows, its body and its bevel. Every length is relative to the
// width of a petal, so the depth reads the same at any size.
//
// By default it draws the refined mark at `fill` of the canvas. `shape` ({ d, top, bot }) draws any
// other shape instead (the ring, the pixel cells), with the same depth as the mark at 60%. `paint`
// replaces the gradient body with markup of its own (the pixel cells in their row colours), and
// `bevel.soften` below 1 keeps the bevel's light and shade tight, for crisp pixel edges.
const markW = (fill, G = {}) => 500 * ((SIZE * fill) / markExtent(G)) * 0.2; // about the width of a petal at its middle
function raised({ fill, G = {}, shape, paint, body, shadow, bevel, glow }) {
  let d, top, bot, w;
  if (shape) ({ d, top, bot } = shape, w = markW(0.6));
  else {
    const k = (SIZE * fill) / markExtent(G);
    d = markPath({ cx: C, cy: C, s: k, ...G });
    const half = (markExtent(G) * k) / 2;
    top = C - half; bot = C + half; w = markW(fill, G);
  }
  const u = (v) => (v * w / 100).toFixed(1); // lengths in hundredths of a petal width
  const soft = bevel.soften ?? 1;
  const defs = [
    body ? `<linearGradient id="body" gradientUnits="userSpaceOnUse" x1="0" y1="${top.toFixed(1)}" x2="0" y2="${bot.toFixed(1)}">
      ${body.map(([o, c]) => `<stop offset="${o}" stop-color="${c}"/>`).join('\n      ')}
    </linearGradient>` : '',
    `<filter id="drop" x="-30%" y="-30%" width="160%" height="160%"><feGaussianBlur stdDeviation="${u(shadow.blur)}"/></filter>`,
    `<filter id="contact" x="-30%" y="-30%" width="160%" height="160%"><feGaussianBlur stdDeviation="${u(shadow.blur * 0.3)}"/></filter>`,
    `<filter id="bevel" x="-10%" y="-10%" width="120%" height="120%">
      <feOffset in="SourceAlpha" dy="-${u(bevel.size)}" result="up"/>
      <feComposite in="SourceAlpha" in2="up" operator="out" result="low"/>
      <feGaussianBlur in="low" stdDeviation="${u(bevel.size * 0.7 * soft)}" result="lowB"/>
      <feFlood flood-color="${bevel.shade}" flood-opacity="${bevel.shadeOpacity}"/>
      <feComposite in2="lowB" operator="in" result="shade"/>
      <feOffset in="SourceAlpha" dy="${u(bevel.size)}" result="down"/>
      <feComposite in="SourceAlpha" in2="down" operator="out" result="high"/>
      <feGaussianBlur in="high" stdDeviation="${u(bevel.size * 0.5 * soft)}" result="highB"/>
      <feFlood flood-color="${bevel.light}" flood-opacity="${bevel.lightOpacity}"/>
      <feComposite in2="highB" operator="in" result="light"/>
      <feMerge><feMergeNode in="shade"/><feMergeNode in="light"/></feMerge>
      <feComposite in2="SourceAlpha" operator="in"/>
    </filter>`,
    glow ? `<filter id="glow" x="-50%" y="-50%" width="200%" height="200%"><feGaussianBlur stdDeviation="${u(glow.blur)}"/></filter>` : '',
  ].filter(Boolean).join('\n    ');
  const marks = [
    glow ? `<path d="${d}" fill="${glow.color}" opacity="${glow.opacity}" filter="url(#glow)"/>` : '',
    `<path d="${d}" fill="${shadow.color}" opacity="${shadow.opacity}" filter="url(#drop)" transform="translate(${u(shadow.dx ?? 0)} ${u(shadow.dy)})"/>`,
    `<path d="${d}" fill="${shadow.color}" opacity="${(shadow.opacity * 0.6).toFixed(2)}" filter="url(#contact)" transform="translate(0 ${u(shadow.dy * 0.25)})"/>`,
    paint ?? `<path d="${d}" fill="url(#body)"/>`,
    `<path d="${d}" fill="#000" filter="url(#bevel)"/>`,
  ].filter(Boolean).join('\n  ');
  return { defs, marks };
}
const face = (stops, x2 = 0, y2 = 1) => `<linearGradient id="face" x1="0" y1="0" x2="${x2}" y2="${y2}">
      ${stops.map(([o, c]) => `<stop offset="${o}" stop-color="${c}"/>`).join('\n      ')}
    </linearGradient>`;
const sheen = (opacity) => `<radialGradient id="sheen" cx="0.5" cy="0" r="0.8">
      <stop offset="0" stop-color="#ffffff" stop-opacity="${opacity}"/>
      <stop offset="1" stop-color="#ffffff" stop-opacity="0"/>
    </radialGradient>`;
// `under` is drawn on the face before the mark and its shadows (the pixel circle's glow cells).
const icon = (file, title, faceDefs, m, withSheen = 0.035, under = '') => {
  files[file] = svg(title, `${faceDefs}\n    ${sheen(withSheen)}\n    ${m.defs}`, `${bg('url(#face)')}
  ${bg('url(#sheen)')}${under ? `\n  ${under}` : ''}
  ${m.marks}`);
};
// The near-black face of the refined icon, a touch lifted at the top.
const DARK = face([[0, '#0b1210'], [0.6, INK], [1, '#020605']]);

// Soft: the refined mark, a little bigger (60%), with a soft teal gradient, a faint light along its
// upper edges and a short soft shadow. The least depth of the four.
icon('soft.svg', 'picolayer: soft', DARK, raised({
  fill: 0.6,
  body: [[0, '#3af8d8'], [1, '#00c7a6']],
  shadow: { color: '#000', opacity: 0.55, blur: 10, dy: 8 },
  bevel: { size: 4, light: '#ffffff', lightOpacity: 0.35, shade: B[900], shadeOpacity: 0.3 },
}));

// Soft bevel: the same, with a slightly deeper bevel (the light and the shade a little wider and
// stronger) and a faint teal light around the mark. The circle, the pixel marks, the white mark and
// the black mark below get the same treatment.
const SOFT_BEVEL = {
  body: [[0, '#4dfadc'], [0.55, TEAL], [1, '#00b898']],
  shadow: { color: '#000', opacity: 0.6, blur: 14, dy: 12 },
  bevel: { size: 8, light: '#ffffff', lightOpacity: 0.5, shade: B[950], shadeOpacity: 0.45 },
  glow: { color: TEAL, opacity: 0.14, blur: 40 },
};
icon('soft-bevel.svg', 'picolayer: soft bevel', DARK, raised({ fill: 0.6, ...SOFT_BEVEL }));

// Soft bevel circle: today's ring, at the size it ships (62% of the canvas across), with the soft
// bevel: the teal gradient, the light along its upper edges (the top of the ring and the bottom of
// the hole) and the shade along its lower ones, the soft shadow and the faint teal light.
{
  const r = RING.r, ro = r + RING.w / 2, ri = r - RING.w / 2;
  // The outer circle clockwise, the hole anticlockwise, so the hole stays open.
  const circ = (rad, sweep) => `M${(C - rad).toFixed(1)} ${C}a${rad.toFixed(1)} ${rad.toFixed(1)} 0 1 ${sweep} ${(2 * rad).toFixed(1)} 0a${rad.toFixed(1)} ${rad.toFixed(1)} 0 1 ${sweep} ${(-2 * rad).toFixed(1)} 0z`;
  icon('circle-soft-bevel.svg', 'Pico: the circle, soft bevel', DARK, raised({
    shape: { d: circ(ro, 1) + circ(ri, 0), top: C - ro, bot: C + ro }, ...SOFT_BEVEL,
  }));
}

// Soft bevel pixel marks: the pixel designs, each cell in its row's colour as before, and the whole
// shape raised with the soft bevel: a tight light along the edges that face up (each step of the
// staircase catches it), a tight shade along the ones that face down, and the soft shadow. The
// large pixel mark keeps the soft bevel's faint teal light; the pixel circle has its own, the dim
// ring of cells, so it gets no blurred one.
{
  const { rows, rectsOf, pathOf } = PIXEL_LARGE;
  icon('pixel-soft-bevel.svg', 'picolayer: pixel, soft bevel', DARK, raised({
    ...SOFT_BEVEL,
    shape: { d: pathOf(rows), top: 0, bot: SIZE },
    paint: `<g shape-rendering="crispEdges">${rectsOf(rows, rowRamp(rows)).join('')}</g>`,
    bevel: { ...SOFT_BEVEL.bevel, soften: 0.35 },
  }));
}
{
  const { rows, halo, colour, rectsOf, pathOf } = PIXEL_CIRCLE;
  icon('circle-pixel-soft-bevel.svg', 'Pico: the circle, in pixels, soft bevel', DARK, raised({
    ...SOFT_BEVEL,
    glow: undefined,
    shape: { d: pathOf(rows), top: 0, bot: SIZE },
    paint: `<g shape-rendering="crispEdges">${rectsOf(rows, colour).join('')}</g>`,
    bevel: { ...SOFT_BEVEL.bevel, soften: 0.35 },
  }), 0.035, `<g shape-rendering="crispEdges">${rectsOf(halo, colour, ' opacity="0.2"').join('')}</g>`);
}

// Black: a plain black face, a touch lifted at the top, for the white marks.
const BLACK = face([[0, '#0d0d0d'], [0.6, '#040404'], [1, '#000000']]);

// White soft bevel on black: the soft bevel mark in white (cooling a little to a pale grey at the
// bottom), with a grey shade along its lower edges, the soft shadow and a faint white light around it.
icon('soft-bevel-white.svg', 'picolayer: soft bevel, white on black', BLACK, raised({
  fill: 0.6,
  body: [[0, '#ffffff'], [0.55, '#f2f5f4'], [1, '#d2d9d7']],
  shadow: { color: '#000', opacity: 0.7, blur: 14, dy: 12 },
  bevel: { size: 8, light: '#ffffff', lightOpacity: 0.9, shade: '#3c4442', shadeOpacity: 0.4 },
  glow: { color: '#ffffff', opacity: 0.08, blur: 40 },
}), 0.03);

// Black soft bevel on the light theme's teal (#0E9682): the soft bevel mark in black, a soft grey
// light along its upper edges, a deep teal shadow down, on a face that deepens a little towards the
// bottom.
icon('soft-bevel-black.svg', 'picolayer: soft bevel, black on the light theme teal', face([[0, '#16a790'], [0.5, TEAL_LIGHT], [1, '#0a8471']]), raised({
  fill: 0.6,
  body: [[0, '#252c2a'], [0.5, '#0c100f'], [1, '#000000']],
  shadow: { color: '#00241d', opacity: 0.55, blur: 14, dy: 12 },
  bevel: { size: 8, light: '#ffffff', lightOpacity: 0.28, shade: '#000000', shadeOpacity: 0.6 },
}), 0.08);

// White pixel on black: the large pixel mark in white, stepping down row by row to a pale grey, as
// the teal one steps down, on black.
{
  const { rows, rectsOf } = PIXEL_LARGE;
  const r0 = rows[0].r, r1 = rows[rows.length - 1].r;
  const WHITES = ['#ffffff', '#eef1f0', '#dde2e0', '#ccd3d0'];
  const colour = (r) => WHITES[Math.min(WHITES.length - 1, Math.floor(((r - r0) / (r1 - r0 + 1)) * WHITES.length))];
  files['pixel-white.svg'] = svg('picolayer: pixel, white on black', '', `${bg('#000')}
  <g shape-rendering="crispEdges">
    ${rectsOf(rows, colour).join('\n    ')}
  </g>`);
}

// Deep teal: the teal mark on a deep teal face instead of near-black, with a longer, softer shadow
// down and to the right, as on the Better Stack icon.
icon('soft-deep.svg', 'picolayer: soft, on deep teal', face([[0, B[800]], [1, '#00231c']]), raised({
  fill: 0.6,
  body: [[0, '#45f9da'], [1, '#00d2ae']],
  shadow: { color: '#001410', opacity: 0.55, blur: 18, dx: 6, dy: 14 },
  bevel: { size: 5, light: '#ffffff', lightOpacity: 0.4, shade: B[900], shadeOpacity: 0.35 },
}), 0.05);

// Mint: the Rex treatment, a pale mint mark that turns teal towards the bottom, on a deep teal face
// that lightens towards the top left, with a soft shadow.
icon('soft-mint.svg', 'picolayer: soft, mint', face([[0, B[600]], [0.5, B[800]], [1, '#001d17']], 0.6, 1), raised({
  fill: 0.6,
  body: [[0, '#f4fffc'], [0.45, '#c4fbef'], [1, '#5eeccf']],
  shadow: { color: '#00140f', opacity: 0.5, blur: 16, dx: 3, dy: 12 },
  bevel: { size: 6, light: '#ffffff', lightOpacity: 0.7, shade: B[600], shadeOpacity: 0.35 },
}), 0.06);

// White tile: the tile (e) with the mark in white instead of cut out, sitting a little above the
// teal on a soft shadow, and bigger: 66% of the canvas instead of 57%, about 17% clear on each side.
// (The flat white one, with no bevel, was dropped.)
const TILE = face([[0, TEAL], [1, B[300]]]);
// Raised: a white that cools slightly towards the bottom and a
// faint teal shade along its lower edges, so each petal reads as a raised piece.
icon('tile-white-raised.svg', 'picolayer: white tile, raised', TILE, raised({
  fill: 0.66,
  body: [[0, '#ffffff'], [1, '#e2f8f2']],
  shadow: { color: B[800], opacity: 0.6, blur: 16, dx: 5, dy: 14 },
  bevel: { size: 7, light: '#ffffff', lightOpacity: 0.9, shade: B[500], shadeOpacity: 0.35 },
}), 0.1);

// Deeper teal: the raised white mark on a teal that deepens towards the bottom, so the white stands
// out more against it (pico's teal is light, and white on it is low-contrast).
icon('tile-white-deep.svg', 'picolayer: white tile, deeper teal', face([[0, TEAL], [0.55, B[300]], [1, B[400]]]), raised({
  fill: 0.66,
  body: [[0, '#ffffff'], [1, '#e2f8f2']],
  shadow: { color: B[900], opacity: 0.6, blur: 16, dx: 5, dy: 14 },
  bevel: { size: 7, light: '#ffffff', lightOpacity: 0.9, shade: B[600], shadeOpacity: 0.35 },
}), 0.1);

// Large: the raised white mark at 70% of the canvas, 15% clear on each side, about as big as it can
// go and still sit inside the icon grid's safe area.
icon('tile-white-large.svg', 'picolayer: white tile, large', TILE, raised({
  fill: 0.7,
  body: [[0, '#ffffff'], [1, '#e2f8f2']],
  shadow: { color: B[800], opacity: 0.6, blur: 16, dx: 5, dy: 14 },
  bevel: { size: 7, light: '#ffffff', lightOpacity: 0.9, shade: B[500], shadeOpacity: 0.35 },
}), 0.1);


for (const [name, body] of Object.entries(files)) writeFileSync(new URL(name, OUT), body);
console.log(Object.keys(files).join('\n'));
