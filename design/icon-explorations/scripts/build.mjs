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

// Pixel circle: the circle on a grid of `CELL` px cells, with a dim glow of cells around its outside.
// The teal steps down a little on every row, a finer gradient than the pixel mark's. `RIN`–`ROUT` is
// the band the ring is sampled from: the shipped ring runs from 204 to 318px, and each cell size
// gets the band that comes out a round outline with no notches or lone cells (at 48px, 190–310:
// three cells thick all round). The glow is the empty cells outside the ring within about 48px of
// it (one cell at 48px, more at smaller cells, fading out); inside, the hole stays dark.
function pixelCircle(CELL, RIN, ROUT) {
  const { X0, GRID, pixelate, rectsOf, pathOf } = grid(CELL);
  const rows = pixelate((x, y) => { const d = Math.hypot(x - C, y - C); return d >= RIN && d <= ROUT; });
  const solid = new Set(rows.flatMap(({ r: row, cells }) => cells.map((c) => `${row},${c}`)));
  const reach = Math.max(1, Math.round(48 / CELL));
  const FADE = [0.2, 0.12, 0.06];
  const halo = []; // one list of rows per step out from the ring
  for (let step = 1; step <= reach; step++) halo.push([]);
  for (let row = 0; row < GRID; row++) {
    const byStep = halo.map(() => []);
    for (let c = 0; c < GRID; c++) {
      if (solid.has(`${row},${c}`)) continue;
      if (Math.hypot(X0 + (c + 0.5) * CELL - C, X0 + (row + 0.5) * CELL - C) < (RIN + ROUT) / 2) continue;
      // How many cells out from the ring, sides or corners (Chebyshev distance).
      let step = 0;
      for (let k = 1; k <= reach && !step; k++) {
        for (let dr = -k; dr <= k && !step; dr++) for (let dc = -k; dc <= k; dc++) if (solid.has(`${row + dr},${c + dc}`)) { step = k; break; }
      }
      if (step) byStep[step - 1].push(c);
    }
    byStep.forEach((cells, i) => { if (cells.length) halo[i].push({ r: row, cells }); });
  }
  const r0 = rows[0].r, r1 = rows[rows.length - 1].r;
  const colour = (row) => mix(TEAL, B[500], Math.max(0, Math.min(1, (row - r0) / (r1 - r0))));
  const glow = halo.map((h, i) => rectsOf(h, colour, ` opacity="${FADE[Math.min(i, FADE.length - 1)]}"`).join('')).join('');
  return { rows, glow, colour, rectsOf, pathOf, across: Math.round((2 * ROUT) / CELL) };
}
const mix = (a, b, t) => '#' + [1, 3, 5].map((i) => Math.round(parseInt(a.slice(i, i + 2), 16) * (1 - t) + parseInt(b.slice(i, i + 2), 16) * t).toString(16).padStart(2, '0')).join('');
const PIXEL_CIRCLE = pixelCircle(48, 190, 310);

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
  const { rows, glow, colour, rectsOf, pathOf } = PIXEL_CIRCLE;
  icon('circle-pixel-soft-bevel.svg', 'Pico: the circle, in pixels, soft bevel', DARK, raised({
    ...SOFT_BEVEL,
    glow: undefined,
    shape: { d: pathOf(rows), top: 0, bot: SIZE },
    paint: `<g shape-rendering="crispEdges">${rectsOf(rows, colour).join('')}</g>`,
    bevel: { ...SOFT_BEVEL.bevel, soften: 0.35 },
  }), 0.035, `<g shape-rendering="crispEdges">${glow}</g>`);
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


// ── The circle ───────────────────────────────────────────────────────────────────────────────────
// Every circle option but today's, the soft bevel one and the soft bevel pixel one, which are above.
const stops = (list) => list.map(([o, c, a]) => `<stop offset="${o}" stop-color="${c}"${a === undefined ? '' : ` stop-opacity="${a}"`}/>`).join('\n      ');

// torus(): the ring as a solid, lit torus, the way macOS and iOS icons have looked since Big Sur. Lit
// from above: `body` runs light to dark from top to bottom, `tube` shades across the tube (dark at
// its inner and outer edges, a little light along its crest), one soft highlight on the upper left,
// a thin rim of light along the lower right, and the shadows it casts on the face (`shadow` long and
// soft, `contact` short and tight, `cast` a faint coloured light all round). `diagonal` runs the body
// from the top left to the bottom right instead (a ring in a gradient). `faceDefs` defines
// `#face` (and anything `over` uses); `over` is drawn on the face before the ring (a sheen, colour).
// The tube's dark and light each fade out in their own colour: fading dark straight into white
// passes through grey (SVG gradients don't premultiply), which shows as bands on a white ring.
function torus({ title, faceDefs, over = '', r = RING.r, w = RING.w * 1.08, body, diagonal = false, tube, streak = 0.85, rim, cast, shadow, contact }) {
  const rin = r - w / 2, rout = r + w / 2;
  const f = (x) => (x / rout).toFixed(3);
  // An arc of the ring between two angles (degrees, clockwise from 3 o'clock, y down).
  const arc = (rad, a0, a1) => {
    const p = (a) => [C + rad * Math.cos((a * Math.PI) / 180), C + rad * Math.sin((a * Math.PI) / 180)].map((v) => v.toFixed(1));
    const [x0, y0] = p(a0), [x1, y1] = p(a1);
    return `M${x0} ${y0} A${rad.toFixed(1)} ${rad.toFixed(1)} 0 0 1 ${x1} ${y1}`;
  };
  return svg(title, `${faceDefs}
    <linearGradient id="body" gradientUnits="userSpaceOnUse" x1="${diagonal ? (C - rout).toFixed(1) : 0}" y1="${(C - rout).toFixed(1)}" x2="${diagonal ? (C + rout).toFixed(1) : 0}" y2="${(C + rout).toFixed(1)}">
      ${stops(body)}
    </linearGradient>
    <radialGradient id="tube" gradientUnits="userSpaceOnUse" cx="${C}" cy="${C}" r="${rout.toFixed(1)}">
      <stop offset="${f(rin)}" stop-color="${tube.dark}" stop-opacity="${tube.inner}"/>
      <stop offset="${f(rin + w * 0.22)}" stop-color="${tube.dark}" stop-opacity="0"/>
      <stop offset="${f(rin + w * 0.22)}" stop-color="#ffffff" stop-opacity="0"/>
      <stop offset="${f(r + w * 0.05)}" stop-color="#ffffff" stop-opacity="${tube.crest}"/>
      <stop offset="${f(rout - w * 0.22)}" stop-color="#ffffff" stop-opacity="0"/>
      <stop offset="${f(rout - w * 0.22)}" stop-color="${tube.dark}" stop-opacity="0"/>
      <stop offset="1" stop-color="${tube.dark}" stop-opacity="${tube.outer}"/>
    </radialGradient>
    <linearGradient id="streak" gradientUnits="userSpaceOnUse" x1="${(C - r).toFixed(1)}" y1="${C}" x2="${C}" y2="${(C - r).toFixed(1)}">
      <stop offset="0" stop-color="#ffffff" stop-opacity="0"/>
      <stop offset="0.5" stop-color="#ffffff" stop-opacity="${streak}"/>
      <stop offset="1" stop-color="#ffffff" stop-opacity="0"/>
    </linearGradient>
    <filter id="shadow" x="-50%" y="-50%" width="200%" height="200%"><feGaussianBlur stdDeviation="${shadow.blur ?? 26}"/></filter>
    <filter id="contact" x="-50%" y="-50%" width="200%" height="200%"><feGaussianBlur stdDeviation="8"/></filter>
    <filter id="cast" x="-50%" y="-50%" width="200%" height="200%"><feGaussianBlur stdDeviation="48"/></filter>
    <filter id="soft" x="-50%" y="-50%" width="200%" height="200%"><feGaussianBlur stdDeviation="7"/></filter>`,
  `${bg('url(#face)')}${over ? `\n  ${over}` : ''}${cast ? `\n  ${ring(r, w, `stroke="${cast.color}" opacity="${cast.opacity}" filter="url(#cast)"`)}` : ''}
  <g transform="translate(${shadow.dx ?? 0} ${shadow.dy})">${ring(r, w, `stroke="${shadow.color}" opacity="${shadow.opacity}" filter="url(#shadow)"`)}</g>
  <g transform="translate(0 ${contact.dy})">${ring(r, w * 0.96, `stroke="${contact.color}" opacity="${contact.opacity}" filter="url(#contact)"`)}</g>
  ${ring(r, w, `stroke="url(#body)"`)}
  ${ring(r, w, `stroke="url(#tube)"`)}${streak ? `
  <path d="${arc(r - w * 0.12, 192, 262)}" fill="none" stroke="url(#streak)" stroke-width="${(w * 0.2).toFixed(1)}" stroke-linecap="round" filter="url(#soft)"/>` : ''}
  <path d="${arc(rout - 3, 20, 110)}" fill="none" stroke="${rim.color}" stroke-opacity="${rim.opacity}" stroke-width="4" filter="url(#contact)"/>`);
}

// 3D circle: today's ring as a solid teal torus on a near-black face (darker than today's circle at
// the top, the same black at the bottom), so the teal carries all the light.
files['circle-3d.svg'] = torus({
  title: 'Pico: the circle, in 3D',
  faceDefs: `${face([[0, '#0a0d0c'], [0.55, '#030504'], [1, '#000000']])}
    <radialGradient id="sheen" cx="0.5" cy="0" r="0.75">
      <stop offset="0" stop-color="#ffffff" stop-opacity="0.04"/>
      <stop offset="1" stop-color="#ffffff" stop-opacity="0"/>
    </radialGradient>`,
  over: bg('url(#sheen)'),
  body: [[0, '#8affea'], [0.3, TEAL], [0.7, B[400]], [1, B[700]]],
  tube: { dark: '#002a22', inner: 0.55, crest: 0.1, outer: 0.6 },
  cast: { color: TEAL, opacity: 0.22 },
  shadow: { color: '#000', opacity: 0.65, dy: 34 },
  contact: { color: '#000', opacity: 0.5, dy: 12 },
  rim: { color: '#b4fff0', opacity: 0.18 },
});

// Dark 3D circle on teal: the colours flipped, a glossy near-black torus on pico's teal, its shadow
// a deep teal on the face, a teal light caught along its lower edge, and a brighter highlight than
// the teal one (black shows a highlight more). On pico's teal, and on a deeper teal.
const DARK_TORUS = {
  body: [[0, '#4b5553'], [0.28, '#1b2120'], [0.7, '#0a0e0d'], [1, '#020403']],
  tube: { dark: '#000000', inner: 0.5, crest: 0.07, outer: 0.55 },
  streak: 0.75,
  rim: { color: '#7dffe6', opacity: 0.45 },
};
files['circle-3d-dark-teal.svg'] = torus({
  title: 'Pico: the circle, dark 3D on teal',
  faceDefs: `${face([[0, '#4df7da'], [0.5, TEAL], [1, '#00cdaa']])}\n    ${sheen(0.14)}`,
  over: bg('url(#sheen)'),
  ...DARK_TORUS,
  shadow: { color: '#00483b', opacity: 0.55, dy: 30 },
  contact: { color: '#002a22', opacity: 0.55, dy: 10 },
});
files['circle-3d-dark-deep.svg'] = torus({
  title: 'Pico: the circle, dark 3D on deeper teal',
  faceDefs: `${face([[0, B[300]], [0.55, B[400]], [1, B[600]]])}\n    ${sheen(0.12)}`,
  over: bg('url(#sheen)'),
  ...DARK_TORUS,
  rim: { color: '#9dffec', opacity: 0.4 },
  shadow: { color: '#00241d', opacity: 0.6, dy: 30 },
  contact: { color: '#001a15', opacity: 0.55, dy: 10 },
});

// Pixel circles at more cell sizes, finest to coarsest. 48px is option g from before.
// The bands are the ones that come out with no lone cells or notches and the most even thickness all
// round, closest to the shipped ring (found by a search over RIN and ROUT).
for (const [CELL, RIN, ROUT] of [[24, 206, 320], [32, 202, 328], [40, 204, 314], [48, 190, 310], [64, 200, 312]]) {
  const P = CELL === 48 ? PIXEL_CIRCLE : pixelCircle(CELL, RIN, ROUT);
  files[`circle-pixel-${CELL}.svg`] = svg(`Pico: the circle, in pixels, ${CELL}px cells`, '', `${bg(INK)}
  <g shape-rendering="crispEdges">
    ${P.glow}
    ${P.rectsOf(P.rows, P.colour).join('\n    ')}
  </g>`);
}

// Today's circle on other faces: the flat teal ring and its glow, as it ships, on deep teal, midnight
// navy, graphite and plum, each a touch lighter at the top. On light paper, where pico's bright teal
// is too pale to read, it is raised with the soft bevel and a soft shadow instead of the glow.
const flatRing = (file, title, faceStops, glow = 0.55) => {
  files[file] = svg(title, `${face(faceStops)}
    ${sheen(0.05)}
    <filter id="glow" x="-50%" y="-50%" width="200%" height="200%">
      <feGaussianBlur stdDeviation="${(22 * K).toFixed(1)}"/>
    </filter>`, `${bg('url(#face)')}
  ${bg('url(#sheen)')}
  ${ring(RING.r, RING.w, `stroke="${TEAL}" opacity="${glow}" filter="url(#glow)"`)}
  ${ring(RING.r, RING.w, `stroke="${TEAL}"`)}`);
};
flatRing('circle-on-deep-teal.svg', 'Pico: the circle on deep teal', [[0, '#0d4a40'], [0.6, '#06302a'], [1, '#03211c']], 0.45);
flatRing('circle-on-navy.svg', 'Pico: the circle on midnight navy', [[0, '#1b2747'], [0.6, '#101931'], [1, '#0a1022']]);
flatRing('circle-on-graphite.svg', 'Pico: the circle on graphite', [[0, '#3b3f46'], [0.6, '#2a2d33'], [1, '#1d1f24']]);
flatRing('circle-on-plum.svg', 'Pico: the circle on plum', [[0, '#33204a'], [0.6, '#221433'], [1, '#170d24']]);
{
  const r = RING.r, ro = r + RING.w / 2, ri = r - RING.w / 2;
  const circ = (rad, sweep) => `M${(C - rad).toFixed(1)} ${C}a${rad.toFixed(1)} ${rad.toFixed(1)} 0 1 ${sweep} ${(2 * rad).toFixed(1)} 0a${rad.toFixed(1)} ${rad.toFixed(1)} 0 1 ${sweep} ${(-2 * rad).toFixed(1)} 0z`;
  icon('circle-on-paper.svg', 'Pico: the circle on paper', face([[0, '#fbfaf6'], [1, '#ebe7dc']]), raised({
    shape: { d: circ(ro, 1) + circ(ri, 0), top: C - ro, bot: C + ro },
    body: [[0, '#3df5d6'], [0.55, '#00dcb8'], [1, '#00b493']],
    shadow: { color: '#0b5247', opacity: 0.35, blur: 16, dy: 12 },
    bevel: { size: 8, light: '#ffffff', lightOpacity: 0.6, shade: B[700], shadeOpacity: 0.4 },
  }), 0.3);
}

// The soft 3D fill: the torus with no gloss (no highlight streak), shaded across its tube in its
// face's deepest colour, a little light along its crest, a rim of light along its lower right, and
// a soft shadow under it in that same deep colour. First drawn for the white rings (C17–C23), then
// for the black ring on colours and on white, and the coloured and white rings on black (C24–C34).
// `edge` is how dark the tube's inner and outer edges get, `crest` how light its middle.
function softTorus({ title, faceDefs, over, w, body, diagonal, deep, edge = [0.32, 0.38], crest = 0.5, rim = { color: '#ffffff', opacity: 0.5 }, shadow = {}, contact = {} }) {
  return torus({
    title, faceDefs, over, ...(w ? { w } : {}), body, diagonal, streak: 0, rim,
    tube: { dark: deep, inner: edge[0], crest, outer: edge[1] },
    shadow: { color: shadow.color ?? deep, opacity: shadow.opacity ?? 0.5, dy: shadow.dy ?? 28, blur: shadow.blur },
    contact: { color: contact.color ?? deep, opacity: contact.opacity ?? 0.35, dy: contact.dy ?? 9 },
  });
}

// The coloured tiles, lighter at the top left and deeper at the bottom: teals and greens away from
// the bright, saturated greens money apps use (Robinhood, Cash App, Chime), and pico's own teal.
// `deep` is each one's shade and shadow colour.
const TILES = {
  teal: { stops: ['#5cf7dd', '#00e4bd', '#00b896'], deep: '#004236' },
  lagoon: { stops: ['#2fd6c6', '#13a9b5', '#0b7896'], deep: '#043f52' },
  petrol: { stops: ['#1f8f93', '#126a72', '#0a4a55'], deep: '#032a31' },
  eucalyptus: { stops: ['#86c2ad', '#5b9e89', '#3c7a68'], deep: '#1d4a3d' },
  pine: { stops: ['#2f7d6a', '#1d5a4c', '#0f3b32'], deep: '#05201a' },
};
const tileFace = (name) => ({
  faceDefs: `${face(TILES[name].stops.map((c, i) => [[0, 0.55, 1][i], c]), 0.35, 1)}\n    ${sheen(0.16)}`,
  over: bg('url(#sheen)'),
  deep: TILES[name].deep,
});
// The gradient tiles, after a gradient app icon (violet into pink into orange, a pale mark shaded in
// the tile's colours). SVG has no mesh gradient, so a diagonal gradient is layered with two soft
// patches of colour and a light at the top left. Sunset is the reference's own colours; aurora runs
// pico's teal into violet; ocean, mint into blue.
const GRADIENTS = {
  sunset: { stops: [[0, '#9b7bff'], [0.5, '#f06fc0'], [1, '#ff9a5c']], patches: ['#8a8cff', '#ffb36b'], deep: '#7a2f6e' },
  aurora: { stops: [[0, '#2ff0cf'], [0.5, '#3fa9e8'], [1, '#7b5cf0']], patches: ['#6ff7dc', '#8f63ff'], deep: '#2a2f7a' },
  ocean: { stops: [[0, '#7cf2d6'], [0.5, '#27b8c9'], [1, '#2d63e0']], patches: ['#a6ffe8', '#3456e8'], deep: '#123a77' },
};
const gradientFace = (name) => {
  const { stops: diagonal, patches: [p1, p2], deep } = GRADIENTS[name];
  return {
    faceDefs: `<linearGradient id="face" x1="0" y1="0" x2="1" y2="1">
      ${stops(diagonal)}
    </linearGradient>
    <radialGradient id="patch1" cx="0.12" cy="0.2" r="0.6"><stop offset="0" stop-color="${p1}" stop-opacity="0.85"/><stop offset="1" stop-color="${p1}" stop-opacity="0"/></radialGradient>
    <radialGradient id="patch2" cx="0.92" cy="0.9" r="0.6"><stop offset="0" stop-color="${p2}" stop-opacity="0.85"/><stop offset="1" stop-color="${p2}" stop-opacity="0"/></radialGradient>
    ${sheen(0.18)}`,
    over: `${bg('url(#patch1)')}\n  ${bg('url(#patch2)')}\n  ${bg('url(#sheen)')}`,
    deep,
  };
};

// White 3D: the soft torus in white on a coloured tile, after the Orca app icon (a glossy white mark
// on a blue tile). The white is tinted by its tile in the shade.
const white = (tint) => [[0, '#ffffff'], [0.45, '#f8fbfa'], [1, tint]];
for (const [name, tint] of [['lagoon', '#d3ebee'], ['petrol', '#cfe1e3'], ['eucalyptus', '#d9e9e2'], ['pine', '#d2e3dd']]) {
  files[`circle-white-3d-${name}.svg`] = softTorus({ title: `Pico: the circle, white 3D on ${name}`, ...tileFace(name), body: white(tint) });
}

// Gradient: the white soft torus on a gradient tile.
for (const [name, tint] of [['sunset', '#f3dcea'], ['aurora', '#dde3f5'], ['ocean', '#d8e8f1']]) {
  files[`circle-gradient-${name}.svg`] = softTorus({
    title: `Pico: the circle on ${name === 'aurora' || name === 'ocean' ? 'an' : 'a'} ${name} gradient`, ...gradientFace(name),
    body: [[0, '#ffffff'], [0.5, '#fbf9fc'], [1, tint]],
    edge: [0.3, 0.34], shadow: { opacity: 0.4, dy: 26 }, contact: { opacity: 0.3 },
  });
}

// Black 3D: the soft torus in black, matte, on pico's teal, the lighter tiles and the gradients (the
// deep petrol and pine are too dark for it). As the white ring is brightest at its top, the black
// one is lit grey at its top and falls to black, its edges go to pure black, and only a faint light
// runs along its crest (more reads as a grey stripe); the rim catches the tile's light.
const BLACK_BODY = [[0, '#525a58'], [0.4, '#1f2524'], [1, '#060808']];
const blackOn = (title, look) => softTorus({
  title, ...look, body: BLACK_BODY, edge: [0.5, 0.55], crest: 0.08,
  rim: { color: '#ffffff', opacity: 0.32 },
  contact: { color: '#000000', opacity: 0.35 },
});
for (const name of ['teal', 'lagoon', 'eucalyptus']) files[`circle-black-3d-${name}.svg`] = blackOn(`Pico: the circle, black 3D on ${name}`, tileFace(name));
for (const name of ['sunset', 'aurora', 'ocean']) files[`circle-black-3d-${name}.svg`] = blackOn(`Pico: the circle, black 3D on a ${name} gradient`, gradientFace(name));

// On white and on black: the soft torus in black on white, and in teal, in a gradient and in white
// on black. The black faces are lifted a little towards the top, as today's icon is, so the soft
// shadow under the ring still shows.
const ON_WHITE = { faceDefs: `${face([[0, '#ffffff'], [0.55, '#f6f7f7'], [1, '#e4e8e7']], 0.35, 1)}\n    ${sheen(0.2)}`, over: bg('url(#sheen)') };
const ON_BLACK = { faceDefs: `${face([[0, '#1c2120'], [0.55, '#0a0c0c'], [1, '#000000']], 0.35, 1)}\n    ${sheen(0.05)}`, over: bg('url(#sheen)') };
files['circle-black-3d-white.svg'] = softTorus({
  title: 'Pico: the circle, black 3D on white', ...ON_WHITE, body: BLACK_BODY, deep: '#000000', edge: [0.5, 0.55], crest: 0.08,
  rim: { color: '#ffffff', opacity: 0.3 }, shadow: { color: '#1b2321', opacity: 0.35 }, contact: { color: '#000000', opacity: 0.3 },
});
files['circle-teal-3d-black.svg'] = softTorus({
  title: 'Pico: the circle, teal 3D on black', ...ON_BLACK,
  body: [[0, '#8afbe7'], [0.45, TEAL], [1, '#00b392']], deep: '#00332a', edge: [0.42, 0.48], crest: 0.28,
  rim: { color: '#c8fff4', opacity: 0.45 }, shadow: { color: '#000000', opacity: 0.75 }, contact: { color: '#000000', opacity: 0.5 },
});
for (const [name, deep] of [['aurora', '#241f6a'], ['sunset', '#5c1f5a']]) {
  files[`circle-${name}-3d-black.svg`] = softTorus({
    title: `Pico: the circle, ${name} 3D on black`, ...ON_BLACK,
    body: GRADIENTS[name].stops, diagonal: true, deep, edge: [0.42, 0.48], crest: 0.28,
    rim: { color: '#ffffff', opacity: 0.4 }, shadow: { color: '#000000', opacity: 0.75 }, contact: { color: '#000000', opacity: 0.5 },
  });
}
files['circle-white-3d-black.svg'] = softTorus({
  title: 'Pico: the circle, white 3D on black', ...ON_BLACK,
  body: [[0, '#ffffff'], [0.45, '#f3f5f5'], [1, '#c9cfce']], deep: '#1e2423', edge: [0.4, 0.46],
  rim: { color: '#ffffff', opacity: 0.45 }, shadow: { color: '#000000', opacity: 0.75 }, contact: { color: '#000000', opacity: 0.5 },
});

// ── Blueprint, for developer builds ──────────────────────────────────────────────────────────────
// The ring on a blueprint, the way Apple marks its beta apps (Xcode-beta): a blue sheet with a fine
// grid (every 32px, stronger every 128px, so lines run through the centre), and the ring's
// construction drawn on it: dash-dot centre lines, its middle circle dashed, and a dimension line
// under it with its diameter. Four ways: the ring as a line drawing (hatched, as a section is), the
// white soft 3D ring, today's neon ring, and the line drawing on a deep teal sheet in pico's colours.
const BLUEPRINTS = {
  blue: { stops: ['#2a66b3', '#1d4f93', '#143b73'], deep: '#0a2346', line: '#d4e6ff' },
  teal: { stops: ['#136470', '#0c4a54', '#06323a'], deep: '#021c21', line: '#c4fff3' },
};
const RO = RING.r + RING.w / 2, RI = RING.r - RING.w / 2; // the shipped ring's edges, 318 and 204
const annulus = (ro, ri) => {
  const c = (rad, sweep) => `M${(C - rad).toFixed(1)} ${C}a${rad.toFixed(1)} ${rad.toFixed(1)} 0 1 ${sweep} ${(2 * rad).toFixed(1)} 0a${rad.toFixed(1)} ${rad.toFixed(1)} 0 1 ${sweep} ${(-2 * rad).toFixed(1)} 0z`;
  return c(ro, 1) + c(ri, 0);
};
// The ring's construction, in the sheet's line colour.
const construction = (line, o = 0.6) => {
  const y = C + RO + 66, ext = y + 22, a = 18; // the dimension line, its extension lines and arrowheads
  return `<g fill="none" stroke="${line}" stroke-opacity="${o}" stroke-width="4">
    <path d="M${C - RO - 52} ${C}H${C + RO + 52}M${C} ${C - RO - 52}V${C + RO + 52}" stroke-dasharray="34 10 6 10"/>
    <circle cx="${C}" cy="${C}" r="${RING.r.toFixed(1)}" stroke-dasharray="14 12"/>
    <path d="M${(C - RO).toFixed(1)} ${C + 40}V${ext.toFixed(1)}M${(C + RO).toFixed(1)} ${C + 40}V${ext.toFixed(1)}M${(C - RO).toFixed(1)} ${y.toFixed(1)}H${(C + RO).toFixed(1)}"/>
  </g>
  <path d="M${(C - RO).toFixed(1)} ${y.toFixed(1)}l${a} -${a / 2.6}v${(2 * a) / 2.6}zM${(C + RO).toFixed(1)} ${y.toFixed(1)}l-${a} -${a / 2.6}v${(2 * a) / 2.6}z" fill="${line}" fill-opacity="${o}"/>
  <text x="${C}" y="${(y - 14).toFixed(1)}" text-anchor="middle" font-family="'JetBrains Mono', ui-monospace, Menlo, monospace" font-size="34" font-weight="500" fill="${line}" fill-opacity="${o}">Ø ${Math.round(2 * RO)}</text>`;
};
const blueprintFace = (name, { marks = true } = {}) => {
  const { stops: [a, b, c], deep, line } = BLUEPRINTS[name];
  return {
    faceDefs: `${face([[0, a], [0.55, b], [1, c]], 0.35, 1)}
    ${sheen(0.1)}
    <pattern id="minor" width="32" height="32" patternUnits="userSpaceOnUse"><rect width="32" height="2" fill="${line}" fill-opacity="0.13"/><rect width="2" height="32" fill="${line}" fill-opacity="0.13"/></pattern>
    <pattern id="major" width="128" height="128" patternUnits="userSpaceOnUse"><rect width="128" height="3" fill="${line}" fill-opacity="0.26"/><rect width="3" height="128" fill="${line}" fill-opacity="0.26"/></pattern>`,
    over: [bg('url(#minor)'), bg('url(#major)'), bg('url(#sheen)'), marks ? construction(line) : ''].filter(Boolean).join('\n  '),
    deep, line,
  };
};
// The line drawing: the ring's two edges drawn thick, its section hatched and lightly filled, so it
// still reads as a solid ring at Dock and menu-bar sizes.
const lineDrawing = (file, title, name) => {
  const { faceDefs, over, line } = blueprintFace(name);
  files[file] = svg(title, `${faceDefs}
    <pattern id="hatch" width="22" height="22" patternUnits="userSpaceOnUse" patternTransform="rotate(45 ${C} ${C})"><rect width="22" height="6" fill="${line}" fill-opacity="0.55"/></pattern>`,
  `${bg('url(#face)')}
  ${over}
  <path d="${annulus(RO, RI)}" fill="${line}" fill-opacity="0.3"/>
  <path d="${annulus(RO, RI)}" fill="url(#hatch)"/>
  <circle cx="${C}" cy="${C}" r="${RO.toFixed(1)}" fill="none" stroke="${line}" stroke-width="12"/>
  <circle cx="${C}" cy="${C}" r="${RI.toFixed(1)}" fill="none" stroke="${line}" stroke-width="12"/>`);
};
lineDrawing('circle-blueprint.svg', 'Pico: the circle on a blueprint', 'blue');
files['circle-blueprint-white-3d.svg'] = softTorus({
  title: 'Pico: the circle, white 3D on a blueprint', ...blueprintFace('blue'),
  body: [[0, '#ffffff'], [0.45, '#f6f9fd'], [1, '#cfdcef']],
});
{
  const { faceDefs, over } = blueprintFace('blue');
  files['circle-blueprint-neon.svg'] = svg('Pico: the circle, neon on a blueprint', `${faceDefs}
    <filter id="glow" x="-50%" y="-50%" width="200%" height="200%">
      <feGaussianBlur stdDeviation="${(22 * K).toFixed(1)}"/>
    </filter>`, `${bg('url(#face)')}
  ${over}
  ${ring(RING.r, RING.w, `stroke="${TEAL}" opacity="0.5" filter="url(#glow)"`)}
  ${ring(RING.r, RING.w, `stroke="${TEAL}"`)}`);
}
lineDrawing('circle-blueprint-teal.svg', 'Pico: the circle on a teal blueprint', 'teal');

// ── Experimental ─────────────────────────────────────────────────────────────────────────────────
// Twelve more styles for the circle, to try out (C39–C50): Liquid Glass, a neon tube, machined
// metal, clay and a sticker (materials), then a conic gradient, segmented arcs, halftone, paper
// layers, an outline, a CRT screen and an eclipse (graphic). Each is the shipped ring's size unless
// its idea needs otherwise.
const T_RO = RING.r + (RING.w * 1.08) / 2, T_RI = RING.r - (RING.w * 1.08) / 2; // the 3D rings' edges
// A point on a circle round the centre, by angle in degrees clockwise from 12 o'clock.
const polar = (r, a) => [C + r * Math.sin((a * Math.PI) / 180), C - r * Math.cos((a * Math.PI) / 180)];
const pt = ([x, y]) => `${x.toFixed(1)} ${y.toFixed(1)}`;
// A slice of the ring between two angles, as a closed shape.
const sector = (ro, ri, a0, a1) => {
  const large = a1 - a0 > 180 ? 1 : 0;
  return `M${pt(polar(ro, a0))}A${ro.toFixed(1)} ${ro.toFixed(1)} 0 ${large} 1 ${pt(polar(ro, a1))}L${pt(polar(ri, a1))}A${ri.toFixed(1)} ${ri.toFixed(1)} 0 ${large} 0 ${pt(polar(ri, a0))}Z`;
};
// A colour along several stops, t from 0 to 1.
const along = (list) => (t) => {
  const i = Math.min(list.length - 2, Math.floor(t * (list.length - 1)));
  return mix(list[i], list[i + 1], t * (list.length - 1) - i);
};
// A conic (angular) gradient on the ring, which SVG lacks: one thin slice per degree, each a little
// wider than a degree and outlined in its own colour, so no seams show between them. The ring keeps
// its edges: the slices are clipped to it.
let conics = 0;
const conic = (ro, ri, colourAt, steps = 360) => {
  const id = `conic${++conics}`;
  const slices = Array.from({ length: steps }, (_, i) => {
    const a0 = (i * 360) / steps, a1 = ((i + 1) * 360) / steps + 0.5;
    const c = colourAt(i / steps);
    return `<path d="${sector(ro + 2, ri - 2, a0, a1)}" fill="${c}" stroke="${c}" stroke-width="1.5"/>`;
  }).join('');
  return `<clipPath id="${id}"><path d="${annulus(ro, ri)}" clip-rule="evenodd"/></clipPath><g clip-path="url(#${id})">${slices}</g>`;
};

// 1 · Liquid Glass: the ring as a piece of glass over a coloured face, after the Liquid Glass icons
// of macOS and iOS 26 (made for real in Icon Composer, which also gives the dark, clear and tinted
// looks). Through it the face is magnified and frosted, a little lighter and teal; light catches its
// outer edge at the top left and its inner edge at the bottom right, and it casts a soft shadow.
{
  const ro = T_RO, ri = T_RI, w = ro - ri;
  const faceBody = `${bg('url(#face)')}
    <circle cx="300" cy="260" r="360" fill="url(#blobA)"/>
    <circle cx="790" cy="800" r="380" fill="url(#blobB)"/>`;
  files['circle-glass.svg'] = svg('Pico: the circle in Liquid Glass', `${face([[0, '#0f3a37'], [0.55, '#081f1f'], [1, '#05100f']], 0.35, 1)}
    <radialGradient id="blobA"><stop offset="0" stop-color="${TEAL}" stop-opacity="0.85"/><stop offset="1" stop-color="${TEAL}" stop-opacity="0"/></radialGradient>
    <radialGradient id="blobB"><stop offset="0" stop-color="#7a63ff" stop-opacity="0.75"/><stop offset="1" stop-color="#6f5cff" stop-opacity="0"/></radialGradient>
    <clipPath id="glass"><path d="${annulus(ro, ri)}" clip-rule="evenodd"/></clipPath>
    <filter id="frost" x="-20%" y="-20%" width="140%" height="140%"><feGaussianBlur stdDeviation="22"/></filter>
    <filter id="drop" x="-30%" y="-30%" width="160%" height="160%"><feGaussianBlur stdDeviation="22"/></filter>
    <radialGradient id="thick" gradientUnits="userSpaceOnUse" cx="${C}" cy="${C}" r="${ro.toFixed(1)}">
      <stop offset="${(ri / ro).toFixed(3)}" stop-color="#ffffff" stop-opacity="0.5"/>
      <stop offset="${((ri + w * 0.18) / ro).toFixed(3)}" stop-color="#ffffff" stop-opacity="0.04"/>
      <stop offset="${((ro - w * 0.3) / ro).toFixed(3)}" stop-color="#ffffff" stop-opacity="0.04"/>
      <stop offset="1" stop-color="#ffffff" stop-opacity="0.45"/>
    </radialGradient>
    <filter id="soft" x="-20%" y="-20%" width="140%" height="140%"><feGaussianBlur stdDeviation="3"/></filter>
    <linearGradient id="litOut" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0" stop-color="#ffffff" stop-opacity="0.95"/><stop offset="0.4" stop-color="#ffffff" stop-opacity="0.12"/>
      <stop offset="0.7" stop-color="#ffffff" stop-opacity="0.1"/><stop offset="1" stop-color="#ffffff" stop-opacity="0.55"/>
    </linearGradient>
    <linearGradient id="litIn" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0" stop-color="#ffffff" stop-opacity="0.3"/><stop offset="0.5" stop-color="#ffffff" stop-opacity="0.08"/>
      <stop offset="1" stop-color="#ffffff" stop-opacity="0.9"/>
    </linearGradient>`, `${faceBody}
  <path d="${annulus(ro, ri)}" fill="#000" fill-rule="evenodd" opacity="0.45" filter="url(#drop)" transform="translate(0 22)"/>
  <g clip-path="url(#glass)">
    <g filter="url(#frost)" transform="translate(${C} ${C}) scale(1.18) translate(-${C} -${C})">${faceBody}</g>
    <path d="${annulus(ro, ri)}" fill="#d8fff7" fill-rule="evenodd" opacity="0.26"/>
    <path d="${annulus(ro, ri)}" fill="url(#thick)" fill-rule="evenodd"/>
  </g>
  <circle cx="${C}" cy="${C}" r="${(ro - 4).toFixed(1)}" fill="none" stroke="url(#litOut)" stroke-width="8"/>
  <circle cx="${C}" cy="${C}" r="${(ri + 3).toFixed(1)}" fill="none" stroke="url(#litIn)" stroke-width="6"/>
  <path d="M${pt(polar(ro - 18, 250))}A${(ro - 18).toFixed(1)} ${(ro - 18).toFixed(1)} 0 0 1 ${pt(polar(ro - 18, 335))}" fill="none" stroke="#ffffff" stroke-opacity="0.75" stroke-width="12" stroke-linecap="round" filter="url(#soft)"/>`);
}

// 2 · Neon tube: today's glow made literal, a glass neon tube bent into the ring on a dark brick wall.
// The tube is teal with a hot, pale core; it lights the wall around it. Its two ends at the bottom
// are painted out in black where they turn back into the wall.
{
  const r = RING.r, tw = 84, gap = [163, 197];
  const tube = `M${pt(polar(r, gap[1]))}A${r} ${r} 0 1 1 ${pt(polar(r, gap[0]))}`;
  const blockout = (a0, a1) => `M${pt(polar(r, a0))}A${r} ${r} 0 0 1 ${pt(polar(r, a1))}`;
  files['circle-neon-tube.svg'] = svg('Pico: the circle as a neon tube', `${face([[0, '#1d2122'], [0.6, '#131617'], [1, '#0b0d0d']], 0.35, 1)}
    <pattern id="bricks" width="128" height="128" patternUnits="userSpaceOnUse">
      <rect width="128" height="4" fill="#000" opacity="0.55"/><rect y="64" width="128" height="4" fill="#000" opacity="0.55"/>
      <rect x="0" width="4" height="64" fill="#000" opacity="0.55"/><rect x="64" y="64" width="4" height="64" fill="#000" opacity="0.55"/>
      <rect y="4" width="128" height="2" fill="#fff" opacity="0.04"/><rect y="68" width="128" height="2" fill="#fff" opacity="0.04"/>
    </pattern>
    <radialGradient id="spill" cx="0.5" cy="0.5" r="0.55"><stop offset="0" stop-color="${TEAL}" stop-opacity="0.38"/><stop offset="0.6" stop-color="${TEAL}" stop-opacity="0.1"/><stop offset="1" stop-color="${TEAL}" stop-opacity="0"/></radialGradient>
    <filter id="wide" x="-50%" y="-50%" width="200%" height="200%"><feGaussianBlur stdDeviation="70"/></filter>
    <filter id="near" x="-50%" y="-50%" width="200%" height="200%"><feGaussianBlur stdDeviation="22"/></filter>
    <filter id="core" x="-20%" y="-20%" width="140%" height="140%"><feGaussianBlur stdDeviation="4"/></filter>`,
  `${bg('url(#face)')}
  ${bg('url(#bricks)')}
  ${bg('url(#spill)')}
  <path d="${tube}" fill="none" stroke="${TEAL}" stroke-width="${tw * 2}" opacity="0.45" filter="url(#wide)"/>
  <path d="${tube}" fill="none" stroke="${TEAL}" stroke-width="${tw}" opacity="0.8" filter="url(#near)"/>
  <path d="${tube}" fill="none" stroke="#000" stroke-width="${tw}" opacity="0.5" filter="url(#near)" transform="translate(0 26)"/>
  <path d="${tube}" fill="none" stroke="${TEAL}" stroke-width="${tw}"/>
  <path d="${tube}" fill="none" stroke="#e6fffa" stroke-width="30" filter="url(#core)"/>
  <path d="${blockout(gap[1], gap[1] + 12)}" fill="none" stroke="#141717" stroke-width="${tw + 2}"/>
  <path d="${blockout(gap[0] - 12, gap[0])}" fill="none" stroke="#141717" stroke-width="${tw + 2}"/>
  ${[gap[0], gap[1]].map((a) => { const [x, y] = polar(r, a); return `<circle cx="${x.toFixed(1)}" cy="${y.toFixed(1)}" r="${tw / 2 + 1}" fill="#141717"/><circle cx="${x.toFixed(1)}" cy="${y.toFixed(1)}" r="18" fill="#050606"/>`; }).join('')}`);
}

// 3 · Metal: the ring as a machined aluminium part on a dark anodised face, the finished part to the
// blueprint's drawing. Light runs round it the way it does on turned metal (bright at the top right
// and bottom left, dark between: a conic gradient), fine concentric grooves from the lathe, a lit
// chamfer on both edges, and a shadow under it.
{
  const ro = T_RO, ri = T_RI;
  const metal = (t) => {
    const v = 0.5 + 0.5 * Math.cos(4 * Math.PI * (t - 0.125));
    return mix('#6b7378', '#f3f5f6', Math.pow(v, 1.4));
  };
  files['circle-metal.svg'] = svg('Pico: the circle in machined metal', `${face([[0, '#2b3033'], [0.55, '#181b1d'], [1, '#0c0e0f']], 0.35, 1)}
    ${sheen(0.06)}
    <clipPath id="part"><path d="${annulus(ro, ri)}" clip-rule="evenodd"/></clipPath>
    <radialGradient id="grooves" gradientUnits="userSpaceOnUse" cx="${C}" cy="${C}" r="7" spreadMethod="repeat">
      <stop offset="0" stop-color="#ffffff" stop-opacity="0"/><stop offset="0.5" stop-color="#ffffff" stop-opacity="0.12"/><stop offset="1" stop-color="#000000" stop-opacity="0.08"/>
    </radialGradient>
    <linearGradient id="light" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0" stop-color="#ffffff" stop-opacity="0.12"/><stop offset="0.5" stop-color="#ffffff" stop-opacity="0"/><stop offset="1" stop-color="#000000" stop-opacity="0.28"/>
    </linearGradient>
    <linearGradient id="chamfer" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0" stop-color="#ffffff" stop-opacity="0.95"/><stop offset="0.5" stop-color="#ffffff" stop-opacity="0.25"/><stop offset="1" stop-color="#ffffff" stop-opacity="0.6"/>
    </linearGradient>
    <filter id="drop" x="-30%" y="-30%" width="160%" height="160%"><feGaussianBlur stdDeviation="20"/></filter>`,
  `${bg('url(#face)')}
  ${bg('url(#sheen)')}
  <path d="${annulus(ro, ri)}" fill="#000" fill-rule="evenodd" opacity="0.7" filter="url(#drop)" transform="translate(0 22)"/>
  <g clip-path="url(#part)">
    ${conic(ro, ri, metal)}
    <rect width="${SIZE}" height="${SIZE}" fill="url(#grooves)"/>
    <rect width="${SIZE}" height="${SIZE}" fill="url(#light)"/>
  </g>
  <circle cx="${C}" cy="${C}" r="${(ro - 4).toFixed(1)}" fill="none" stroke="url(#chamfer)" stroke-width="8"/>
  <circle cx="${C}" cy="${C}" r="${(ri + 4).toFixed(1)}" fill="none" stroke="url(#chamfer)" stroke-width="8"/>
  <circle cx="${C}" cy="${C}" r="${(ro - 9).toFixed(1)}" fill="none" stroke="#000" stroke-opacity="0.25" stroke-width="2"/>
  <circle cx="${C}" cy="${C}" r="${(ri + 9).toFixed(1)}" fill="none" stroke="#000" stroke-opacity="0.25" stroke-width="2"/>`);
}

const DEPTH = 44; // how thick the clay is
// 4 · Clay: the ring modelled in plasticine, after Clay's logo (chunky arches of coloured
// modelling clay): a thick slab with soft, rounded edges, its depth showing below it, an outline a
// little uneven as if pressed by hand, saturated matte colour and a slightly lumpy surface. The
// rounding comes from SVG's own lighting: the shape's alpha, blurred, is lit as a height map from
// the top left, with a broad, dull sheen. The light is blurred a little after: the filters work in
// 8 bits, and the steps in the height map otherwise show as fine contour lines.
{
  // The outline, a little uneven: the radius wanders by a few pixels round the ring.
  const wobble = (r0, seed) => (a) => r0 + 3.2 * Math.sin(3 * a + seed) + 2 * Math.sin(5 * a + seed * 2.1) + 1.2 * Math.sin(8 * a + seed * 0.7);
  const blob = (rOf) => {
    const n = 96, P = Array.from({ length: n }, (_, i) => {
      const a = (i / n) * 2 * Math.PI, r = rOf(a);
      return [C + r * Math.cos(a), C - DEPTH / 2 + r * Math.sin(a)];
    });
    // A smooth closed curve through the points (Catmull-Rom as cubic Béziers).
    let d = `M${pt(P[0])}`;
    for (let i = 0; i < n; i++) {
      const p0 = P[(i - 1 + n) % n], p1 = P[i], p2 = P[(i + 1) % n], p3 = P[(i + 2) % n];
      d += `C${pt([p1[0] + (p2[0] - p0[0]) / 6, p1[1] + (p2[1] - p0[1]) / 6])} ${pt([p2[0] - (p3[0] - p1[0]) / 6, p2[1] - (p3[1] - p1[1]) / 6])} ${pt(p2)}`;
    }
    return d + 'Z';
  };
  const shape = blob(wobble(RO + 8, 1.3)) + blob(wobble(RI - 8, 4.1));
  const side = Array.from({ length: 12 }, (_, i) => `<path d="${shape}" fill-rule="evenodd" transform="translate(0 ${((DEPTH * (i + 1)) / 12).toFixed(1)})"/>`).join('');
  const clay = (id, blur, height, k) => `<filter id="${id}" x="-15%" y="-15%" width="130%" height="130%" color-interpolation-filters="sRGB">
      <feGaussianBlur in="SourceAlpha" stdDeviation="${blur}" result="height"/>
      <feDiffuseLighting in="height" surfaceScale="${height}" diffuseConstant="${k}" lighting-color="#ffffff" result="rawDiffuse">
        <feDistantLight azimuth="225" elevation="48"/>
      </feDiffuseLighting>
      <feGaussianBlur in="rawDiffuse" stdDeviation="3" result="diffuse"/>
      <feSpecularLighting in="height" surfaceScale="${height}" specularConstant="0.35" specularExponent="9" lighting-color="#ffffff" result="rawSheen">
        <feDistantLight azimuth="225" elevation="58"/>
      </feSpecularLighting>
      <feGaussianBlur in="rawSheen" stdDeviation="3" result="sheen"/>
      <feComposite in="SourceGraphic" in2="diffuse" operator="arithmetic" k1="1" result="lit"/>
      <feComposite in="sheen" in2="SourceAlpha" operator="in" result="sheenIn"/>
      <feComposite in="lit" in2="sheenIn" operator="arithmetic" k2="1" k3="0.45"/>
      <feComposite in2="SourceAlpha" operator="in"/>
    </filter>`;
  files['circle-clay.svg'] = svg('Pico: the circle in clay', `${face([[0, '#ffffff'], [0.6, '#f7f8f8'], [1, '#eceeee']], 0.35, 1)}
    ${clay('front', 32, 24, 1.3)}
    ${clay('wall', 14, 12, 1.15)}
    <filter id="contact" x="-30%" y="-30%" width="160%" height="160%"><feGaussianBlur stdDeviation="16"/></filter>`,
  `${bg('url(#face)')}
  <path d="${shape}" fill-rule="evenodd" fill="#0b3b33" opacity="0.32" filter="url(#contact)" transform="translate(0 ${DEPTH + 18})"/>
  <g fill="#0b9c84" filter="url(#wall)">${side}<path d="${shape}" fill-rule="evenodd"/></g>
  <path d="${shape}" fill-rule="evenodd" fill="#12d2b0" filter="url(#front)"/>`);
}

// 5 · Sticker: the ring as a die-cut vinyl sticker on a laptop lid, flat teal with a thick white
// border, lifted a little off the lid on a soft shadow, with the vinyl's gloss across its top left.
{
  const border = 42, ro = RO + border, ri = RI - border;
  files['circle-sticker.svg'] = svg('Pico: the circle as a sticker', `${face([[0, '#43474d'], [0.55, '#33363b'], [1, '#26282c']], 0.35, 1)}
    ${sheen(0.1)}
    <clipPath id="vinyl"><path d="${annulus(ro, ri)}" clip-rule="evenodd"/></clipPath>
    <linearGradient id="gloss" x1="0.1" y1="0.05" x2="0.6" y2="0.55">
      <stop offset="0" stop-color="#ffffff" stop-opacity="0"/><stop offset="0.35" stop-color="#ffffff" stop-opacity="0.5"/>
      <stop offset="0.5" stop-color="#ffffff" stop-opacity="0.08"/><stop offset="1" stop-color="#ffffff" stop-opacity="0"/>
    </linearGradient>
    <filter id="lift" x="-30%" y="-30%" width="160%" height="160%"><feGaussianBlur stdDeviation="12"/></filter>
    <filter id="edge" x="-10%" y="-10%" width="120%" height="120%"><feGaussianBlur stdDeviation="2"/></filter>`,
  `${bg('url(#face)')}
  ${bg('url(#sheen)')}
  <path d="${annulus(ro, ri)}" fill="#000" fill-rule="evenodd" opacity="0.5" filter="url(#lift)" transform="translate(0 12)"/>
  <path d="${annulus(ro, ri)}" fill="#fbfbf9" fill-rule="evenodd"/>
  <path d="${annulus(ro, ri)}" fill="none" stroke="#c9ccc9" stroke-width="3" filter="url(#edge)"/>
  ${ring(RING.r, RING.w, `stroke="${TEAL}"`)}
  <g clip-path="url(#vinyl)"><rect width="${SIZE}" height="${SIZE}" fill="url(#gloss)"/></g>`);
}

// 6 · Conic gradient: the colour runs round the ring, pico's teal at the top through cyan and blue
// to violet at the bottom and back up the other side, so it meets itself with no seam, with a glow
// in the same colours. In the app it could turn slowly while work runs.
{
  const round = along([TEAL, '#1fd3ee', '#4d8dff', '#8a5cff', '#4d8dff', '#1fd3ee', TEAL]);
  const body = conic(RO, RI, round);
  files['circle-conic.svg'] = svg('Pico: the circle in a conic gradient', `${face([[0, '#101314'], [0.55, '#060707'], [1, '#000000']])}
    <filter id="glow" x="-50%" y="-50%" width="200%" height="200%"><feGaussianBlur stdDeviation="${(22 * K).toFixed(1)}"/></filter>`,
  `${bg('url(#face)')}
  <g filter="url(#glow)" opacity="0.6">${body}</g>
  ${body}`);
}

// 7 · Segmented arcs: the ring cut into ten segments, like Pico's spinner while work runs: the
// segment at the top right is the head, full teal, and each one behind it, anticlockwise, fades. The
// icon and the mascot then share one picture of "working".
{
  const N = 10, step = 360 / N, gap = 7, head = 1;
  const FADE = [1, 0.86, 0.74, 0.64, 0.56, 0.5, 0.45, 0.41, 0.38, 0.36];
  const segs = Array.from({ length: N }, (_, k) => {
    const d = (head - k + N) % N;
    return `<path d="${sector(RO, RI, k * step + gap / 2, (k + 1) * step - gap / 2)}" fill="${TEAL}" opacity="${FADE[d]}"/>`;
  }).join('');
  files['circle-segments.svg'] = svg('Pico: the circle in segments', `${face([[0, '#101314'], [0.55, '#060707'], [1, '#000000']])}
    <filter id="glow" x="-50%" y="-50%" width="200%" height="200%"><feGaussianBlur stdDeviation="${(22 * K).toFixed(1)}"/></filter>`,
  `${bg('url(#face)')}
  <g filter="url(#glow)" opacity="0.55">${segs}</g>
  ${segs}`);
}

// 8 · Halftone: the ring and its glow drawn in dots on a 38px grid, as print does it. Dots in the
// ring are big enough to touch, so it reads solid with a beaded edge; outside it they shrink as
// they move away, which is the glow (a shorter glow inside the hole). Pairs with Pico's pixel art.
{
  const CELL = 38, X0 = C - CELL / 2 - Math.ceil((C - CELL / 2) / CELL) * CELL, rmax = CELL * 0.6;
  const dots = [];
  for (let y = X0 + CELL / 2; y < SIZE; y += CELL) for (let x = X0 + CELL / 2; x < SIZE; x += CELL) {
    const d = Math.hypot(x - C, y - C), out = Math.max(RI - d, d - RO); // < 0 inside the ring
    let r;
    if (out <= -CELL * 0.3) r = rmax;
    else r = CELL * 0.5 * Math.exp(-(out + CELL * 0.3) / (d < RI ? 34 : 64));
    if (r >= 1.2) dots.push(`<circle cx="${x.toFixed(1)}" cy="${y.toFixed(1)}" r="${r.toFixed(1)}"/>`);
  }
  files['circle-halftone.svg'] = svg('Pico: the circle in halftone', face([[0, '#101314'], [0.55, '#060707'], [1, '#000000']]),
  `${bg('url(#face)')}
  <g fill="${TEAL}">${dots.join('')}</g>`);
}

// 9 · Paper layers: three rings cut from paper and stacked on a paper card, deep teal at the bottom
// to pico's teal on top, each a little narrower than the one under it and casting a soft shadow on
// it: picolayer, literally. A fine grain over everything makes it paper.
{
  const LAYERS = [[46, '#0a4a41'], [23, '#0c9a80'], [0, TEAL]];
  const layers = LAYERS.map(([out, colour]) => `
  <path d="${annulus(RO + out, RI - out)}" fill="#000" fill-rule="evenodd" opacity="0.35" filter="url(#lift)" transform="translate(0 9)"/>
  <path d="${annulus(RO + out, RI - out)}" fill="${colour}" fill-rule="evenodd"/>
  <path d="${annulus(RO + out, RI - out)}" fill="url(#edge)" fill-rule="evenodd"/>`).join('');
  files['circle-paper.svg'] = svg('Pico: the circle in paper layers', `${face([[0, '#f8f5ee'], [0.55, '#efeadf'], [1, '#e4ddcd']], 0.35, 1)}
    <linearGradient id="edge" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0" stop-color="#ffffff" stop-opacity="0.18"/><stop offset="1" stop-color="#000000" stop-opacity="0.1"/>
    </linearGradient>
    <filter id="lift" x="-30%" y="-30%" width="160%" height="160%"><feGaussianBlur stdDeviation="9"/></filter>
    <filter id="grain" x="0" y="0" width="100%" height="100%">
      <feTurbulence type="fractalNoise" baseFrequency="0.85" numOctaves="2" seed="3" result="n"/>
      <feColorMatrix in="n" type="matrix" values="0 0 0 0 0  0 0 0 0 0  0 0 0 0 0  0 0 0 0.1 0"/>
    </filter>`,
  `${bg('url(#face)')}${layers}
  <rect width="${SIZE}" height="${SIZE}" filter="url(#grain)"/>`);
}

// 10 · Outline: the bold ring's outline, its two edges as thin teal lines (a double ring), with a
// faint glow. For places that want one colour and a light touch: the menu bar, favicons, docs.
{
  const lw = 28;
  const lines = `<circle cx="${C}" cy="${C}" r="${(RO - lw / 2).toFixed(1)}" fill="none" stroke="${TEAL}" stroke-width="${lw}"/>
  <circle cx="${C}" cy="${C}" r="${(RI + lw / 2).toFixed(1)}" fill="none" stroke="${TEAL}" stroke-width="${lw}"/>`;
  files['circle-outline.svg'] = svg('Pico: the circle in outline', `${face([[0, '#15161b'], [0.5, '#060607'], [1, '#000000']])}
    <filter id="glow" x="-50%" y="-50%" width="200%" height="200%"><feGaussianBlur stdDeviation="18"/></filter>`,
  `${bg('url(#face)')}
  <g filter="url(#glow)" opacity="0.6">${lines}</g>
  ${lines}`);
}

// 11 · CRT phosphor: the neon ring glowing on a curved CRT screen set in a dark bezel, the terminal
// look taken back to its roots: scanlines across it, bloom round the ring, a slight red and blue
// fringe either side (the beams not quite converging), a vignette and a glare on the glass.
{
  const m = 96, sw = SIZE - 2 * m, sr = 150, k = 0.8;
  const r = RING.r * k, w = RING.w * k;
  const screen = `<rect x="${m}" y="${m}" width="${sw}" height="${sw}" rx="${sr}"/>`;
  files['circle-crt.svg'] = svg('Pico: the circle on a CRT', `${face([[0, '#34363a'], [0.55, '#222326'], [1, '#141517']], 0.35, 1)}
    ${sheen(0.08)}
    <clipPath id="screen">${screen}</clipPath>
    <radialGradient id="tube" cx="0.5" cy="0.48" r="0.62"><stop offset="0" stop-color="#0b2722"/><stop offset="0.7" stop-color="#061512"/><stop offset="1" stop-color="#010504"/></radialGradient>
    <pattern id="scan" width="8" height="8" patternUnits="userSpaceOnUse"><rect y="5" width="8" height="3" fill="#000" opacity="0.42"/></pattern>
    <linearGradient id="glare" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0" stop-color="#ffffff" stop-opacity="0.13"/><stop offset="0.35" stop-color="#ffffff" stop-opacity="0.03"/><stop offset="0.36" stop-color="#ffffff" stop-opacity="0"/>
    </linearGradient>
    <filter id="bloom" x="-50%" y="-50%" width="200%" height="200%"><feGaussianBlur stdDeviation="30"/></filter>
    <filter id="near" x="-50%" y="-50%" width="200%" height="200%"><feGaussianBlur stdDeviation="7"/></filter>
    <filter id="inset" x="-10%" y="-10%" width="120%" height="120%"><feGaussianBlur stdDeviation="16"/></filter>`,
  `${bg('url(#face)')}
  ${bg('url(#sheen)')}
  <rect x="${m - 10}" y="${m - 10}" width="${sw + 20}" height="${sw + 20}" rx="${sr + 10}" fill="#0b0c0d"/>
  <g clip-path="url(#screen)">
    <rect width="${SIZE}" height="${SIZE}" fill="url(#tube)"/>
    ${ring(r, w, `stroke="${TEAL}" opacity="0.7" filter="url(#bloom)"`)}
    <g style="mix-blend-mode:screen">
      <g transform="translate(-5 0)">${ring(r, w, `stroke="#ff3b6b" opacity="0.35"`)}</g>
      <g transform="translate(5 0)">${ring(r, w, `stroke="#3b6bff" opacity="0.35"`)}</g>
    </g>
    ${ring(r, w, `stroke="#7dfde6" filter="url(#near)"`)}
    ${ring(r, w * 0.92, `stroke="${TEAL}"`)}
    ${ring(r, w * 0.3, `stroke="#e8fffb" opacity="0.6" filter="url(#near)"`)}
    <rect width="${SIZE}" height="${SIZE}" fill="url(#scan)"/>
    <rect x="${m}" y="${m}" width="${sw}" height="${sw}" rx="${sr}" fill="none" stroke="#000" stroke-width="40" opacity="0.8" filter="url(#inset)"/>
    <rect width="${SIZE}" height="${SIZE}" fill="url(#glare)"/>
  </g>`);
}

// 12 · Eclipse: the ring as the corona of a total eclipse round a dark moon. As in a photograph of
// one, the light is brightest in a thin band hugging the moon's edge, and beyond it streams out
// unevenly: long soft plumes up and to the right, down and to the left and off to the sides, short
// elsewhere. It is drawn as a thin ray every 3 degrees, each as long as the corona reaches at its
// angle, softened together, then finer, sparser rays on top for the streaks, and a smooth glow
// over the band nearest the moon. White at the edge, turning to pico's teal and fading out.
{
  const moon = RI + 40;
  // How far the corona reaches beyond the moon's edge at each angle (clockwise from 12 o'clock).
  const lobe = (a, at, width) => { const d = ((a - at + 540) % 360) - 180; return Math.exp(-((d / width) ** 2)); };
  const reach = (a) => 46 + 170 * lobe(a, 18, 22) + 150 * lobe(a, 205, 28) + 95 * lobe(a, 100, 18) + 80 * lobe(a, 262, 22) + 45 * lobe(a, 318, 14) + 30 * lobe(a, 150, 12);
  // A fixed, repeatable unevenness from ray to ray.
  const jitter = (i) => 0.85 + 0.3 * ((Math.sin(i * 12.9898) * 43758.5453) % 1 + 1) % 1;
  const ray = (a, len, hw) => `M${pt(polar(moon - 6, a - hw))}L${pt(polar(moon + len, a))}L${pt(polar(moon - 6, a + hw))}Z`;
  const soft = Array.from({ length: 120 }, (_, i) => ray(i * 3, reach(i * 3) * jitter(i), 8)).join('');
  const streaks = Array.from({ length: 72 }, (_, i) => { const a = i * 5 + 2; return ray(a, reach(a) * 1.25 * jitter(i + 300), 1.2); }).join('');
  const far = moon + 300;
  const STARS = [[150, 160, 1.8], [860, 130, 1.4], [905, 470, 1.2], [118, 560, 1.3], [230, 880, 1.6], [820, 900, 1.6], [540, 92, 1.1]];
  files['circle-eclipse.svg'] = svg('Pico: the circle as an eclipse', `${face([[0, '#0a0d10'], [0.55, '#040608'], [1, '#000000']], 0.35, 1)}
    <radialGradient id="corona" gradientUnits="userSpaceOnUse" cx="${C}" cy="${C}" r="${far}">
      <stop offset="${(moon / far).toFixed(3)}" stop-color="#ffffff"/>
      <stop offset="${((moon + 34) / far).toFixed(3)}" stop-color="#d8fff6" stop-opacity="0.95"/>
      <stop offset="${((moon + 110) / far).toFixed(3)}" stop-color="${TEAL}" stop-opacity="0.55"/>
      <stop offset="${((moon + 210) / far).toFixed(3)}" stop-color="${TEAL}" stop-opacity="0.18"/>
      <stop offset="1" stop-color="${TEAL}" stop-opacity="0"/>
    </radialGradient>
    <radialGradient id="inner" gradientUnits="userSpaceOnUse" cx="${C}" cy="${C}" r="${moon + 80}">
      <stop offset="${(moon / (moon + 80)).toFixed(3)}" stop-color="#ffffff"/>
      <stop offset="${((moon + 30) / (moon + 80)).toFixed(3)}" stop-color="#e2fff9" stop-opacity="0.75"/>
      <stop offset="1" stop-color="${TEAL}" stop-opacity="0"/>
    </radialGradient>
    <radialGradient id="earthshine" cx="0.42" cy="0.4" r="0.7"><stop offset="0" stop-color="#07110f"/><stop offset="1" stop-color="#000101"/></radialGradient>
    <filter id="plume" x="-50%" y="-50%" width="200%" height="200%"><feGaussianBlur stdDeviation="28"/></filter>
    <filter id="streak" x="-50%" y="-50%" width="200%" height="200%"><feGaussianBlur stdDeviation="5"/></filter>
    <filter id="haze" x="-50%" y="-50%" width="200%" height="200%"><feGaussianBlur stdDeviation="60"/></filter>
    <filter id="limb" x="-50%" y="-50%" width="200%" height="200%"><feGaussianBlur stdDeviation="7"/></filter>`,
  `${bg('url(#face)')}
  ${STARS.map(([x, y, r]) => `<circle cx="${x}" cy="${y}" r="${r}" fill="#ffffff" opacity="0.55"/>`).join('')}
  <path d="${soft}" fill="${TEAL}" opacity="0.35" filter="url(#haze)"/>
  <path d="${soft}" fill="url(#corona)" filter="url(#plume)"/>
  <path d="${streaks}" fill="url(#corona)" opacity="0.3" filter="url(#streak)"/>
  <circle cx="${C}" cy="${C}" r="${moon + 80}" fill="url(#inner)"/>
  <circle cx="${C}" cy="${C}" r="${moon + 8}" fill="none" stroke="#ffffff" stroke-width="30" opacity="0.85" filter="url(#limb)"/>
  <circle cx="${C}" cy="${C}" r="${moon}" fill="url(#earthshine)"/>
  <circle cx="${C}" cy="${C}" r="${moon}" fill="none" stroke="#ffffff" stroke-width="3" opacity="0.9"/>`);
}

for (const [name, body] of Object.entries(files)) writeFileSync(new URL(name, OUT), body);
console.log(Object.keys(files).join('\n'));
