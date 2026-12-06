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
  return { X0, GRID, pixelate, rectsOf };
}
// Teal stepping down row by row over the shape's rows, as in Mistral's gradient rows.
const RAMP = [TEAL, B[300], B[400], B[500]];
const rowRamp = (rows) => {
  const r0 = rows[0].r, r1 = rows[rows.length - 1].r;
  return (r) => RAMP[Math.max(0, Math.min(RAMP.length - 1, Math.floor(((r - r0) / (r1 - r0 + 1)) * RAMP.length)))];
};

// Pixel: the mark sampled onto a coarse grid, teal stepping down row by row.
// After Mistral's pixel M and its gradient rows: the 45° edges become clean staircases.
{
  const { pixelate, rectsOf } = grid(32);
  const polys = petalPolygons(at());
  const rows = pixelate((x, y) => polys.some((poly) => {
    let hit = false;
    for (let i = 0, j = poly.length - 1; i < poly.length; j = i++) {
      const [xi, yi] = poly[i], [xj, yj] = poly[j];
      if ((yi > y) !== (yj > y) && x < ((xj - xi) * (y - yi)) / (yj - yi) + xi) hit = !hit;
    }
    return hit;
  }));
  files['pixel.svg'] = svg('picolayer: pixel', '', `${bg(INK)}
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

// Pixel circle: the circle on a grid 1.5× as coarse as the pixel mark's (48px cells, about 21 across),
// with a dim ring of cells around its outside for its glow. The teal steps down a little on every
// row, a finer gradient than the pixel mark's.
{
  const CELL = 48, { X0, GRID, pixelate, rectsOf } = grid(CELL);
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
  files['circle-pixel.svg'] = svg('Pico: the circle, in pixels', '', `${bg(INK)}
  <g shape-rendering="crispEdges">
    ${rectsOf(halo, colour, ' opacity="0.2"').join('\n    ')}
    ${rectsOf(rows, colour).join('\n    ')}
  </g>`);
}

for (const [name, body] of Object.entries(files)) writeFileSync(new URL(name, OUT), body);
console.log(Object.keys(files).join('\n'));
