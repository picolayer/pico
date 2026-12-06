// Draws the mascot sketches for docs/design/mascot-ideas.md: one SVG per idea in svg/, rendered to
// 1024×1024 PNGs in png/ with headless Chrome (so they match what a browser shows), plus an
// overview sheet of all of them, Pico's menu-bar and Dynamic Island sheets, and Pico's menu-bar
// template images in menubar/ (written pixel for pixel, not through Chrome).
//   bun docs/design/mascots/build.mjs
import { writeFileSync, mkdirSync, rmSync } from 'fs';
import { deflateSync } from 'zlib';
import { execFileSync } from 'child_process';
import { fileURLToPath, pathToFileURL } from 'url';
import { tmpdir } from 'os';
import { join } from 'path';

const ROOT = fileURLToPath(new URL('.', import.meta.url));
const CHROME = process.env.CHROME ?? '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome';
const TMP = join(tmpdir(), 'picolayer-mascots');

// pico's colours (design/icon-explorations/tokens.json): the teal, its darker steps, and the
// teal-tinted near-black.
const C = {
  teal: '#00f0c8', t300: '#38ddbb', t400: '#00bb9b', t500: '#009e83', t600: '#00846d',
  t700: '#00705d', t800: '#005c4b', t900: '#004e40', t950: '#003228',
  mint: '#ccf4e8', mint50: '#e9faf5',
  bg: '#050c0a', n100: '#f0f6f4', n900: '#101917', n800: '#1f2926', n700: '#38433f', n500: '#6a7673', n400: '#99a4a0',
};

const FONT = `font-family="Inter, -apple-system, 'SF Pro Text', 'Helvetica Neue', sans-serif"`;
const svg = (title, body, defs = '') => `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1024 1024" width="1024" height="1024">
  <title>pico mascot sketch: ${title}</title>
  <defs>${defs}</defs>
  <rect width="1024" height="1024" fill="${C.bg}"/>
${body}
</svg>
`;
// Name and one line under each sketch, so the PNGs make sense on their own.
const caption = (name, line) => `
  <text x="512" y="938" text-anchor="middle" ${FONT} font-size="34" font-weight="600" fill="${C.mint50}" letter-spacing="-0.5">${name}</text>
  <text x="512" y="980" text-anchor="middle" ${FONT} font-size="22" fill="${C.n400}">${line}</text>`;
const glow = (id, sd) => `<filter id="${id}" x="-50%" y="-50%" width="200%" height="200%"><feGaussianBlur stdDeviation="${sd}"/></filter>`;

// ── 1 · Pico: today's neon ring with a face, as pixel art, with its six states ──────────────────
// A 24×24 sprite. The ring is the body (the app icon as it ships); the dark hole is the face.
const N = 24, MID = 11.5;
const dist = (x, y) => Math.hypot(x - MID, y - MID);
const rowTeal = (y) => ['#00f0c8', '#00f0c8', '#00e6c0', '#00dcb8', '#00d2b0', '#00c8a8', '#00bea0', '#00b498'][Math.min(7, Math.floor(y / 3))];

// Angle of a cell around a centre: 0 at the top, clockwise.
const angleAt = (x, y, mid) => (Math.atan2(y - mid, x - mid) * 180 / Math.PI + 450) % 360;
// While it works, a dark arc runs round the ring with a faded tail; `spin` turns it (degrees).
const arc = (a, spin) => { const r = (a - spin + 360) % 360; return r > 250 ? 'dark' : r > 210 ? 'tail' : null; };
// Blocked: the ring breaks open at the top right, under the barrier.
const broken = (a) => a >= 26 && a <= 60;

function pico(pose, spin = 0) {
  const cells = []; // [x, y, colour, opacity]
  for (let y = 0; y < N; y++) for (let x = 0; x < N; x++) {
    const d = dist(x, y);
    if (d <= 8.4) cells.push([x, y, '#0b1d19', 1]); // the hole: the face
    else if (d <= 10.7) {
      const a = angleAt(x, y, MID);
      let col = rowTeal(y), op = 1;
      if (pose === 'asleep') { col = C.t800; }
      if (pose === 'working') { const k = arc(a, spin); if (k === 'dark') col = C.t900; if (k === 'tail') op = 0.55; }
      if (pose === 'blocked' && broken(a)) continue;
      cells.push([x, y, col, op]);
    }
  }
  // Arms and feet.
  const limb = pose === 'asleep' ? C.t800 : C.t400;
  for (const [x, y] of [[0, 13], [23, 13], [0, 14], [23, 14]]) cells.push([x, y, limb, 1]);
  for (const x of [7, 8, 15, 16]) cells.push([x, 23, limb, 1]);
  const eye = C.mint50;
  const put = (pts, col = eye) => pts.forEach(([x, y]) => cells.push([x, y, col, 1]));
  if (pose === 'idle') { put([[8, 9], [8, 10], [8, 11], [9, 9], [9, 10], [9, 11], [14, 9], [14, 10], [14, 11], [15, 9], [15, 10], [15, 11]]); put([[10, 14], [13, 14], [11, 15], [12, 15]]); }
  if (pose === 'working') { put([[9, 10], [10, 10], [9, 11], [10, 11], [15, 10], [16, 10], [15, 11], [16, 11]]); put([[11, 15], [12, 15], [13, 15]]); }
  if (pose === 'needs') {
    put([[7, 8], [8, 8], [9, 8], [7, 9], [8, 9], [9, 9], [7, 10], [8, 10], [9, 10], [14, 8], [15, 8], [16, 8], [14, 9], [15, 9], [16, 9], [14, 10], [15, 10], [16, 10]]);
    put([[11, 14], [12, 14], [11, 15], [12, 15]]);
  }
  if (pose === 'done') { put([[7, 11], [8, 10], [9, 10], [10, 11], [13, 11], [14, 10], [15, 10], [16, 11]]); put([[9, 14], [14, 14], [10, 15], [11, 15], [12, 15], [13, 15]]); }
  if (pose === 'asleep') { put([[7, 11], [8, 11], [9, 11], [14, 11], [15, 11], [16, 11]], C.t300); put([[11, 15], [12, 15]], C.t300); }
  if (pose === 'blocked') {
    // Squeezed eyes (> <) and a wobbly mouth: pushing, and not getting through.
    put([[7, 8], [8, 9], [9, 10], [8, 11], [7, 12], [16, 8], [15, 9], [14, 10], [15, 11], [16, 12]]);
    put([[9, 15], [10, 14], [11, 15], [12, 15], [13, 14], [14, 15]]);
  }
  return cells;
}
// The picolayer star, in pixels, for "needs you", and a z for "asleep". Drawn outside the sprite.
const STAR = [[3, 0], [3, 1], [2, 2], [3, 2], [4, 2], [0, 3], [1, 3], [2, 3], [3, 3], [4, 3], [5, 3], [6, 3], [2, 4], [3, 4], [4, 4], [3, 5], [3, 6]];
const ZED = [[0, 0], [1, 0], [2, 0], [2, 1], [1, 2], [0, 3], [0, 4], [1, 4], [2, 4]];
// A road barrier for "blocked": a striped board on two legs. M mint, T teal stripe, l leg.
const ascii = (rows, map) => rows.flatMap((r, y) => [...r].map((ch, x) => [x, y, ch]).filter(([, , ch]) => map[ch])).map(([x, y, ch]) => [x, y, ...map[ch]]);
const BARRIER = ascii(['MMTTMMTTMM', 'TMMTTMMTTM', '.l......l.', '.l......l.'], { M: [C.mint50, 1], T: [C.t500, 1], l: [C.t400, 1] });
const cellsSvg = (cells, ox, oy, s) => cells.map(([x, y, col, op]) =>
  `<rect x="${ox + x * s}" y="${oy + y * s}" width="${s}" height="${s}" fill="${col}"${op < 1 ? ` fill-opacity="${op}"` : ''}/>`).join('');
function picoPose(pose, ox, oy, s) {
  let out = cellsSvg(pico(pose), ox, oy, s);
  if (pose === 'needs') out += cellsSvg(STAR.map(([x, y]) => [x + 20, y - 5, C.teal, 1]), ox, oy, s);
  if (pose === 'asleep') out += cellsSvg(ZED.map(([x, y]) => [x + 21, y - 5, C.t300, 1]), ox, oy, s);
  if (pose === 'working') out += cellsSvg([[24, 4], [26, 3], [28, 2]].map(([x, y]) => [x, y, C.t300, 1]), ox, oy, s);
  if (pose === 'blocked') out += cellsSvg(BARRIER.map(([x, y, c, o]) => [x + 18, y - 4, c, o]), ox, oy, s);
  return out;
}
const POSES = [['idle', 'idle'], ['working', 'working'], ['needs', 'needs you'], ['blocked', 'blocked'], ['done', 'done'], ['asleep', 'asleep']];
const poseX = (i) => 512 + (i - 2.5) * 160 - 60; // six columns, 160 apart, sprites 120 wide
const picoSvg = svg('Pico', `
  <g shape-rendering="crispEdges">${picoPose('idle', 512 - 12 * 22, 70, 22)}</g>
  <g shape-rendering="crispEdges">${POSES.map(([p], i) => picoPose(p, poseX(i), 672, 5)).join('')}</g>
  ${POSES.map(([, label], i) => `<text x="${poseX(i) + 60}" y="830" text-anchor="middle" ${FONT} font-size="20" fill="${C.n400}">${label}</text>`).join('')}
  ${caption('Pico', 'today’s neon ring with a face · the ring is a spinner while it works')}`);

// ── 1b · Pico in the menu bar: a template image, one colour, at 16 and 18 px ───────────────────
// macOS draws a template image in the menu bar's own colour (black on a light bar, white on a dark
// one) and reads only its alpha, so every pose has to read by shape alone. Each sprite is drawn
// on its own grid, pixel for pixel; the @2x files double every pixel.
const MB = {
  16: {
    ring: [
      '................',
      '.....######.....',
      '...##########...',
      '..###......###..',
      '..##........##..',
      '.##..........##.',
      '.##..........##.',
      '.##..........##.',
      '.##..........##.',
      '.##..........##.',
      '.##..........##.',
      '..##........##..',
      '..###......###..',
      '...##########...',
      '.....######.....',
      '................',
    ],
    limbs: [[0, 7], [0, 8], [15, 7], [15, 8], [4, 15], [5, 15], [10, 15], [11, 15]],
    star: [[14, 0], [13, 1], [14, 1], [15, 1], [14, 2]],
    face: {
      idle: [[5, 6], [5, 7], [10, 6], [10, 7], [6, 9], [9, 9], [7, 10], [8, 10]],
      working: [[6, 7], [6, 8], [11, 7], [11, 8], [8, 10], [9, 10]],
      needs: [[4, 5], [5, 5], [4, 6], [5, 6], [10, 5], [11, 5], [10, 6], [11, 6], [7, 9], [8, 9], [7, 10], [8, 10]],
      blocked: [[4, 6], [5, 7], [4, 8], [11, 6], [10, 7], [11, 8], [6, 10], [7, 10], [8, 10], [9, 10]],
      done: [[4, 7], [5, 6], [6, 7], [9, 7], [10, 6], [11, 7], [5, 9], [10, 9], [6, 10], [7, 10], [8, 10], [9, 10]],
      asleep: [[4, 7], [5, 7], [6, 7], [9, 7], [10, 7], [11, 7], [7, 10], [8, 10]],
    },
  },
  18: {
    ring: [
      '..................',
      '......######......',
      '....##########....',
      '...####....####...',
      '..###........###..',
      '..##..........##..',
      '.##............##.',
      '.##............##.',
      '.##............##.',
      '.##............##.',
      '.##............##.',
      '.##............##.',
      '..##..........##..',
      '..###........###..',
      '...####....####...',
      '....##########....',
      '......######......',
      '..................',
    ],
    limbs: [[0, 8], [0, 9], [17, 8], [17, 9], [5, 17], [6, 17], [11, 17], [12, 17]],
    star: [[16, 0], [15, 1], [16, 1], [17, 1], [16, 2]],
    face: {
      idle: [[5, 7], [6, 7], [5, 8], [6, 8], [11, 7], [12, 7], [11, 8], [12, 8], [7, 10], [10, 10], [8, 11], [9, 11]],
      working: [[6, 8], [7, 8], [6, 9], [7, 9], [12, 8], [13, 8], [12, 9], [13, 9], [9, 12], [10, 12]],
      needs: [[5, 6], [6, 6], [5, 7], [6, 7], [5, 8], [6, 8], [11, 6], [12, 6], [11, 7], [12, 7], [11, 8], [12, 8], [8, 11], [9, 11], [8, 12], [9, 12]],
      blocked: [[5, 5], [6, 6], [7, 7], [6, 8], [5, 9], [12, 5], [11, 6], [10, 7], [11, 8], [12, 9], [7, 12], [8, 12], [9, 12], [10, 12]],
      done: [[5, 8], [6, 7], [7, 8], [10, 8], [11, 7], [12, 8], [6, 10], [11, 10], [7, 11], [8, 11], [9, 11], [10, 11]],
      asleep: [[5, 8], [6, 8], [7, 8], [10, 8], [11, 8], [12, 8], [8, 11], [9, 11]],
    },
  },
};
// One pose as [x, y, alpha] cells.
function tiny(size, pose, spin = 0) {
  const { ring, limbs, star, face } = MB[size], mid = (size - 1) / 2;
  const near = (x, y) => star.some(([sx, sy]) => Math.abs(sx - x) <= 1 && Math.abs(sy - y) <= 1);
  const cells = [];
  ring.forEach((row, y) => [...row].forEach((ch, x) => {
    if (ch !== '#') return;
    const a = angleAt(x, y, mid);
    if (pose === 'blocked' && broken(a)) return;
    if (pose === 'needs' && near(x, y)) return; // a clear moat round the star
    const k = pose === 'working' ? arc(a, spin) : null;
    cells.push([x, y, k === 'dark' ? 0.22 : k === 'tail' ? 0.55 : 1]);
  }));
  for (const [x, y] of [...limbs, ...face[pose]]) cells.push([x, y, 1]);
  if (pose === 'needs') for (const [x, y] of star) cells.push([x, y, 1]);
  return pose === 'asleep' ? cells.map(([x, y]) => [x, y, 0.4]) : cells;
}
const tinySvg = (cells, ox, oy, s, ink) => cells.map(([x, y, a]) =>
  `<rect x="${ox + x * s}" y="${oy + y * s}" width="${s}" height="${s}" fill="${ink}"${a < 1 ? ` fill-opacity="${a}"` : ''}/>`).join('');
const MB_POSES = POSES.map(([p, label]) => [p, label]);

// A PNG, straight from pixels: 8-bit RGBA, no filtering.
const CRC = Array.from({ length: 256 }, (_, n) => { let c = n; for (let k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1; return c >>> 0; });
const crc32 = (buf) => { let c = 0xffffffff; for (const b of buf) c = CRC[(c ^ b) & 0xff] ^ (c >>> 8); return (c ^ 0xffffffff) >>> 0; };
function png(w, h, rgba) {
  const chunk = (type, data) => {
    const body = Buffer.concat([Buffer.from(type), data]), len = Buffer.alloc(4), crc = Buffer.alloc(4);
    len.writeUInt32BE(data.length); crc.writeUInt32BE(crc32(body));
    return Buffer.concat([len, body, crc]);
  };
  const ihdr = Buffer.alloc(13); ihdr.writeUInt32BE(w, 0); ihdr.writeUInt32BE(h, 4); ihdr[8] = 8; ihdr[9] = 6;
  const raw = Buffer.alloc((w * 4 + 1) * h);
  for (let y = 0; y < h; y++) rgba.copy(raw, y * (w * 4 + 1) + 1, y * w * 4, (y + 1) * w * 4);
  return Buffer.concat([Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]), chunk('IHDR', ihdr), chunk('IDAT', deflateSync(raw)), chunk('IEND', Buffer.alloc(0))]);
}
// A template image: black, with the pose in the alpha channel.
function templatePng(size, pose, scale) {
  const w = size * scale, rgba = Buffer.alloc(w * w * 4);
  for (const [x, y, a] of tiny(size, pose)) for (let dy = 0; dy < scale; dy++) for (let dx = 0; dx < scale; dx++)
    rgba[((y * scale + dy) * w + x * scale + dx) * 4 + 3] = Math.round(a * 255);
  return png(w, w, rgba);
}

// The menu-bar sheet: both grids blown up, every pose at both sizes, and Pico in a light and a dark
// menu bar at Retina size (1 pt = 2 px).
function checker(x, y, w, h, s) {
  let out = `<rect x="${x}" y="${y}" width="${w}" height="${h}" fill="#0d1613"/>`;
  for (let j = 0; j < h / s; j++) for (let i = 0; i < w / s; i++) if ((i + j) % 2) out += `<rect x="${x + i * s}" y="${y + j * s}" width="${s}" height="${s}" fill="#141e1b"/>`;
  return out;
}
function menuBar(y, light, pose) {
  const bg = light ? '#e6e8e8' : '#1e2022', ink = light ? '#1d1d1f' : '#f2f2f2', x0 = 40, w = 944, h = 48;
  const sys = `font-family="-apple-system, 'SF Pro Text', Inter, sans-serif"`;
  // Right to left: the clock, the battery, Wi-Fi, then Pico.
  const clockX = x0 + w - 24, battX = clockX - 268, wifiX = battX - 56, picoX = wifiX - 60;
  const wifi = [14, 9.5, 5].map((r, i) => `<path d="M${wifiX + 16 - r} ${y + 30 - r * 0.25} A${r} ${r} 0 0 1 ${wifiX + 16 + r} ${y + 30 - r * 0.25}" stroke="${ink}" stroke-width="3.4" fill="none" stroke-linecap="round" transform="rotate(0)"/>`).join('')
    + `<circle cx="${wifiX + 16}" cy="${y + 31}" r="2.6" fill="${ink}"/>`;
  return `
  <rect x="${x0}" y="${y}" width="${w}" height="${h}" rx="10" fill="${bg}"/>
  <text x="${x0 + 28}" y="${y + 32}" ${sys} font-size="26" font-weight="700" fill="${ink}">Finder</text>
  ${['File', 'Edit', 'View'].map((t, i) => `<text x="${x0 + 136 + i * 92}" y="${y + 32}" ${sys} font-size="26" fill="${ink}">${t}</text>`).join('')}
  <g shape-rendering="crispEdges">${tinySvg(tiny(18, pose), picoX, y + 6, 2, ink)}</g>
  ${wifi}
  <rect x="${battX}" y="${y + 13}" width="46" height="22" rx="6" fill="none" stroke="${ink}" stroke-opacity="0.45" stroke-width="2.4"/>
  <rect x="${battX + 4}" y="${y + 17}" width="30" height="14" rx="3" fill="${ink}"/>
  <rect x="${battX + 48}" y="${y + 20}" width="3" height="8" rx="1.5" fill="${ink}" fill-opacity="0.45"/>
  <text x="${clockX}" y="${y + 32}" text-anchor="end" ${sys} font-size="26" font-weight="500" fill="${ink}">Sun 6 Dec  9:41</text>`;
}
function menuBarSheet() {
  const grid = (size, x, y, s) => {
    const lines = Array.from({ length: size + 1 }, (_, i) =>
      `<line x1="${x + i * s}" y1="${y}" x2="${x + i * s}" y2="${y + size * s}"/><line x1="${x}" y1="${y + i * s}" x2="${x + size * s}" y2="${y + i * s}"/>`).join('');
    return `${checker(x, y, size * s, size * s, s)}
      <g shape-rendering="crispEdges">${tinySvg(tiny(size, 'idle'), x, y, s, C.n100)}</g>
      <g stroke="${C.n800}" stroke-width="1" shape-rendering="crispEdges">${lines}</g>`;
  };
  const colX = (i) => 512 + (i - 2.5) * 150;
  const row = (size, y, s) => MB_POSES.map(([p], i) => {
    const w = size * s, x = colX(i) - w / 2;
    return `${checker(x - 8, y - 8, w + 16, w + 16, 4)}<g shape-rendering="crispEdges">${tinySvg(tiny(size, p), x, y, s, C.n100)}</g>`;
  }).join('');
  const label = (t, x, y, anchor = 'middle', fill = C.n400) => `<text x="${x}" y="${y}" text-anchor="${anchor}" ${FONT} font-size="20" fill="${fill}">${t}</text>`;
  return svg('Pico in the menu bar', `
  ${grid(16, 212, 76, 16)}${grid(18, 532, 60, 16)}
  ${label('16 × 16', 212 + 128, 388)}${label('18 × 18', 532 + 144, 388)}
  ${row(16, 436, 5)}${row(18, 548, 5)}
  ${label('16', 26, 482, 'start', C.n500)}${label('18', 26, 598, 'start', C.n500)}
  ${MB_POSES.map(([, l], i) => label(l, colX(i), 672)).join('')}
  ${menuBar(716, true, 'idle')}${menuBar(790, false, 'needs')}
  ${label('at Retina size in a light bar (idle) and a dark bar (needs you)', 512, 872)}
  ${caption('Pico in the menu bar', 'one colour, as a template image · macOS paints it to suit the bar')}`);
}

// ── 1c · Pico in the Dynamic Island: the spinner pose in the compact view ──────────────────────
// iPhone 16 Pro, in points: screen 402 wide, the island 126 × 37 at rest, 11 from the top. In the
// compact view it widens to hold a leading and a trailing part. Pico's 24-cell grid is 24 pt here,
// one cell per point, so it lands on whole pixels at @3x.
const IP = { w: 402, islandTop: 11, islandH: 37, rest: 126, compact: 224 };
function island(cx, top, k, pose, count, spin = 0) {
  const w = IP.compact * k, h = IP.islandH * k, x = cx - w / 2;
  const picoX = x + 8 * k, picoY = top + (IP.islandH - 24) / 2 * k;
  const lens = cx + (IP.rest / 2 - 19) * k;
  return `<rect x="${x}" y="${top}" width="${w}" height="${h}" rx="${h / 2}" fill="#000"/>
    <circle cx="${lens}" cy="${top + h / 2}" r="${5.5 * k}" fill="#07090d"/><circle cx="${lens}" cy="${top + h / 2}" r="${2.4 * k}" fill="#0d1220"/>
    <g>${cellsSvg(pico(pose, spin), picoX, picoY, k)}</g>
    <text x="${x + w - 15 * k}" y="${top + h / 2 + 6.2 * k}" text-anchor="end" font-family="-apple-system, 'SF Pro Rounded', 'SF Pro Text', Inter, sans-serif" font-size="${17.5 * k}" font-weight="600" fill="${C.teal}">${count}</text>`;
}
function minimal(cx, top, k) {
  const h = IP.islandH * k, w = IP.rest * k, gap = 8 * k, total = w + gap + h, x = cx - total / 2;
  return `<rect x="${x}" y="${top}" width="${w}" height="${h}" rx="${h / 2}" fill="#000"/>
    <rect x="${x + w * 0.16}" y="${top + h * 0.36}" width="${w * 0.42}" height="${h * 0.28}" rx="${h * 0.14}" fill="${C.n700}" fill-opacity="0.5"/>
    <circle cx="${x + w + gap + h / 2}" cy="${top + h / 2}" r="${h / 2}" fill="#000"/>
    <g>${cellsSvg(pico('working'), x + w + gap + (h - 24 * k) / 2, top + (h - 24 * k) / 2, k)}</g>`;
}
function islandSheet() {
  const k = 2.3, sw = IP.w * k, sx = (1024 - sw) / 2, sy = 46, sh = 300, r = 62 * k;
  const sys = `font-family="-apple-system, 'SF Pro Text', Inter, sans-serif"`;
  const pt = (v) => sx + v * k, ink = '#f5f7f6';
  const statusY = sy + 35.5 * k;
  const wifiX = pt(338), battX = pt(357);
  const wifi = [10.5, 7, 3.6].map((rr) => `<path d="M${wifiX - rr * k} ${statusY - 4 * k - rr * 0.3 * k} A${rr * k} ${rr * k} 0 0 1 ${wifiX + rr * k} ${statusY - 4 * k - rr * 0.3 * k}" stroke="${ink}" stroke-width="${2.2 * k}" fill="none" stroke-linecap="round"/>`).join('')
    + `<circle cx="${wifiX}" cy="${statusY - 3.4 * k}" r="${1.6 * k}" fill="${ink}"/>`;
  const phone = `
  <clipPath id="screen"><rect x="${sx}" y="${sy}" width="${sw}" height="${sh + r}" rx="${r}"/></clipPath>
  <rect x="${sx - 9}" y="${sy - 9}" width="${sw + 18}" height="${sh + r}" rx="${r + 9}" fill="${C.n800}"/>
  <g clip-path="url(#screen)">
    <rect x="${sx}" y="${sy}" width="${sw}" height="${sh + r}" fill="url(#wall)"/>
    <circle cx="${sx + sw * 0.78}" cy="${sy + 230}" r="260" fill="${C.teal}" opacity="0.16" filter="url(#blob)"/>
    <text x="${pt(52)}" y="${statusY}" text-anchor="middle" ${sys} font-size="${17 * k}" font-weight="600" fill="${ink}">9:41</text>
    ${wifi}
    <rect x="${battX}" y="${statusY - 11.5 * k}" width="${25 * k}" height="${12 * k}" rx="${4 * k}" fill="none" stroke="${ink}" stroke-opacity="0.4" stroke-width="${1 * k}"/>
    <rect x="${battX + 2 * k}" y="${statusY - 9.5 * k}" width="${17 * k}" height="${8 * k}" rx="${2.2 * k}" fill="${ink}"/>
    <rect x="${battX + 26 * k}" y="${statusY - 7.5 * k}" width="${1.6 * k}" height="${4 * k}" rx="${0.8 * k}" fill="${ink}" fill-opacity="0.4"/>
    ${island(512, sy + IP.islandTop * k, k, 'working', 3)}
  </g>
  <rect x="${sx - 20}" y="${sy + sh - 150}" width="${sw + 40}" height="${150 + r}" fill="url(#fade)"/>`;
  // Eight frames of the spinner, each on the island's black.
  const frames = Array.from({ length: 8 }, (_, i) => {
    const x = 90 + i * 108, y = 404;
    return `<rect x="${x}" y="${y}" width="88" height="88" rx="22" fill="#000"/>
      <g shape-rendering="crispEdges">${cellsSvg(pico('working', i * 45), x + 8, y + 8, 3)}</g>`;
  }).join('');
  // The same spot in other states, and the minimal view, two by two.
  const kk = 1.8, TW = 450, TH = 96;
  const tile = (cx, y, body) => `<rect x="${cx - TW / 2}" y="${y}" width="${TW}" height="${TH}" rx="24" fill="url(#wall2)"/>${body}`;
  const ty = (y) => y + (TH - IP.islandH * kk) / 2;
  const label = (t, x, y) => `<text x="${x}" y="${y}" text-anchor="middle" ${FONT} font-size="20" fill="${C.n400}">${t}</text>`;
  return svg('Pico in the Dynamic Island', `
  ${phone}
  ${frames}
  ${label('the arc moves one step each time the activity updates · iOS doesn’t loop animations here', 512, 540)}
  ${tile(272, 576, island(272, ty(576), kk, 'needs', 2))}${tile(752, 576, island(752, ty(576), kk, 'blocked', 1))}
  ${label('needs you · 2 waiting on you', 272, 698)}${label('blocked · 1 stuck', 752, 698)}
  ${tile(272, 730, island(272, ty(730), kk, 'done', '✓ 4'))}${tile(752, 730, minimal(752, ty(730), kk))}
  ${label('done · 4 finished', 272, 852)}${label('minimal · sharing the island with another app', 752, 852)}
  ${caption('Pico in the Dynamic Island', 'compact view · Pico at work on the left, how many tasks are running on the right')}`,
    `<linearGradient id="wall" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="${C.t800}"/><stop offset="0.6" stop-color="#0d2a24"/><stop offset="1" stop-color="${C.n900}"/></linearGradient>
     <linearGradient id="wall2" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="${C.t900}"/><stop offset="1" stop-color="${C.n800}"/></linearGradient>
     <linearGradient id="fade" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="${C.bg}" stop-opacity="0"/><stop offset="0.55" stop-color="${C.bg}"/></linearGradient>
     ${glow('blob', 60)}`);
}

// Pico at work, spinning: an animated SVG to open in a browser (8 frames, 0.1 s each).
const spinSvg = () => {
  const n = 8, frames = Array.from({ length: n }, (_, i) =>
    `<g opacity="0"><animate attributeName="opacity" values="${Array.from({ length: n }, (_, j) => +(i === j)).join(';')}" dur="0.8s" calcMode="discrete" repeatCount="indefinite"/>${cellsSvg(pico('working', i * 45), 48, 48, 16)}</g>`).join('');
  return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 480 480" width="480" height="480">
  <title>Pico at work: the ring spins</title>
  <rect width="480" height="480" fill="${C.bg}"/>
  <g shape-rendering="crispEdges">${frames}</g>
</svg>
`;
};

// ── 2 · The petal crew: the picolayer mark with faces, the lead in the middle ─────────────────
// The four petals of the refined mark (design/icon-explorations/svg/refined.svg), pushed out from
// the centre as if just sent off, each with eyes; the star in the gap between them is the lead.
const PETALS = [
  ['M225.29 458.75L458.75 225.29C469.37 214.66 482.07 220.66 488.51 242.25C501.53 285.84 502.79 345.1 423.94 423.94C345.1 502.79 285.84 501.53 242.25 488.51C220.66 482.07 214.66 469.37 225.29 458.75Z', -1, -1],
  ['M565.25 225.29L798.71 458.75C809.34 469.37 803.34 482.07 781.75 488.51C738.16 501.53 678.9 502.79 600.06 423.94C521.21 345.1 522.47 285.84 535.49 242.25C541.93 220.66 554.63 214.66 565.25 225.29Z', 1, -1],
  ['M798.71 565.25L565.25 798.71C554.63 809.34 541.93 803.34 535.49 781.75C522.47 738.16 521.21 678.9 600.06 600.06C678.9 521.21 738.16 522.47 781.75 535.49C803.34 541.93 809.34 554.63 798.71 565.25Z', 1, 1],
  ['M458.75 798.71L225.29 565.25C214.66 554.63 220.66 541.93 242.25 535.49C285.84 522.47 345.1 521.21 423.94 600.06C502.79 678.9 501.53 738.16 488.51 781.75C482.07 803.34 469.37 809.34 458.75 798.71Z', -1, 1],
];
// Petal centres (by eye) in the mark's own coordinates, and the direction each looks.
const PETAL_EYES = [[365, 365], [659, 365], [659, 659], [365, 659]];
function petalCrew() {
  const push = 34;
  const petals = PETALS.map(([d, sx, sy], i) => {
    const [cx, cy] = PETAL_EYES[i];
    // Eyes look towards the lead in the middle.
    const lx = -sx * 4, ly = -sy * 4;
    return `<g transform="translate(${sx * push} ${sy * push})">
      <path d="${d}" fill="url(#petal)"/>
      <ellipse cx="${cx - 17}" cy="${cy + 2}" rx="11" ry="14" fill="${C.bg}"/><ellipse cx="${cx + 17}" cy="${cy + 2}" rx="11" ry="14" fill="${C.bg}"/>
      <circle cx="${cx - 17 + lx}" cy="${cy - 2 + ly}" r="3.5" fill="${C.mint50}"/><circle cx="${cx + 17 + lx}" cy="${cy - 2 + ly}" r="3.5" fill="${C.mint50}"/>
    </g>`;
  }).join('');
  // Dotted paths from each petal back to where it sits in the mark.
  const trails = [[-1, -1], [1, -1], [1, 1], [-1, 1]].map(([sx, sy]) =>
    `<line x1="${512 + sx * 120}" y1="${512 + sy * 120}" x2="${512 + sx * 178}" y2="${512 + sy * 178}" stroke="${C.t600}" stroke-width="5" stroke-linecap="round" stroke-dasharray="0 16"/>`).join('');
  const star = 'M512 400 C524 478 546 500 624 512 C546 524 524 546 512 624 C500 546 478 524 400 512 C478 500 500 478 512 400Z';
  return svg('The petal crew', `
  <g transform="translate(512 470) scale(0.86) translate(-512 -512)">
    ${trails}
    <path d="${star}" fill="${C.mint50}" filter="url(#soft)" opacity="0.45"/>
    <path d="${star}" fill="${C.mint50}"/>
    <ellipse cx="496" cy="505" rx="7" ry="9" fill="${C.bg}"/><ellipse cx="528" cy="505" rx="7" ry="9" fill="${C.bg}"/>
    <path d="M502 527 Q512 535 522 527" stroke="${C.bg}" stroke-width="4" fill="none" stroke-linecap="round"/>
    ${petals}
  </g>
  ${caption('The petal crew', 'the picolayer mark with faces · the star is the lead, the petals are the workers')}`,
    `<linearGradient id="petal" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="${C.teal}"/><stop offset="1" stop-color="${C.t400}"/></linearGradient>${glow('soft', 18)}`);
}

// ── 3 · Moon: a moon jellyfish; seen from above its bell is a ring around four petals ─────────
function moon() {
  const cx = 512, cy = 330, rx = 250, ry = 190;
  // The four petals of the mark, squashed into the bell as the moon jelly's four rings.
  const petals = PETALS.map(([d]) => `<path d="${d}" fill="${C.teal}" fill-opacity="0.55"/>`).join('');
  const tentacles = Array.from({ length: 13 }, (_, i) => {
    const t = i / 12, a = Math.PI * (0.06 + 0.88 * t);
    const x0 = cx - Math.cos(a) * rx * 0.98, y0 = cy + Math.sin(a) * ry * 0.55;
    const len = 300 + 70 * Math.sin(i * 1.7), w = 22 * (i % 2 ? 1 : -1);
    return `<path d="M${x0} ${y0} C${x0 + w} ${y0 + len * 0.3} ${x0 - w} ${y0 + len * 0.6} ${x0 + w * 0.5} ${y0 + len}" stroke="url(#tent)" stroke-width="5" fill="none" stroke-linecap="round"/>`;
  }).join('');
  const arms = [-58, -20, 20, 58].map((dx, i) => {
    const x0 = cx + dx, y0 = cy + ry * 0.45, s = i % 2 ? 1 : -1;
    return `<path d="M${x0 - 14} ${y0} C${x0 + s * 40} ${y0 + 90} ${x0 - s * 40} ${y0 + 170} ${x0 + s * 10} ${y0 + 260} C${x0 + s * 30} ${y0 + 170} ${x0 - s * 20} ${y0 + 90} ${x0 + 14} ${y0}Z" fill="${C.teal}" fill-opacity="0.22" stroke="${C.teal}" stroke-opacity="0.5" stroke-width="3"/>`;
  }).join('');
  const motes = [[170, 200, 4], [860, 260, 5], [800, 120, 3], [230, 520, 3], [880, 600, 4], [140, 760, 3], [760, 820, 3], [300, 110, 3]]
    .map(([x, y, r]) => `<circle cx="${x}" cy="${y}" r="${r}" fill="${C.teal}" fill-opacity="0.5"/>`).join('');
  return svg('Moon', `
  ${motes}
  <g>${tentacles}</g>
  <g>${arms}</g>
  <ellipse cx="${cx}" cy="${cy}" rx="${rx + 30}" ry="${ry + 30}" fill="${C.teal}" opacity="0.18" filter="url(#halo)"/>
  <ellipse cx="${cx}" cy="${cy}" rx="${rx}" ry="${ry}" fill="url(#bell)"/>
  <g transform="translate(${cx} ${cy}) scale(0.5 0.39) translate(-512 -512)">${petals}</g>
  <ellipse cx="${cx}" cy="${cy}" rx="${rx}" ry="${ry}" fill="none" stroke="${C.teal}" stroke-width="20" opacity="0.5" filter="url(#rim)"/>
  <ellipse cx="${cx}" cy="${cy}" rx="${rx}" ry="${ry}" fill="none" stroke="${C.teal}" stroke-width="9"/>
  <ellipse cx="${cx - 26}" cy="${cy - 4}" rx="10" ry="13" fill="${C.bg}"/><ellipse cx="${cx + 26}" cy="${cy - 4}" rx="10" ry="13" fill="${C.bg}"/>
  <circle cx="${cx - 23}" cy="${cy - 8}" r="3.5" fill="${C.mint50}"/><circle cx="${cx + 29}" cy="${cy - 8}" r="3.5" fill="${C.mint50}"/>
  <path d="M${cx - 11} ${cy + 20} Q${cx} ${cy + 29} ${cx + 11} ${cy + 20}" stroke="${C.bg}" stroke-width="4.5" fill="none" stroke-linecap="round"/>
  ${caption('Moon', 'a moon jellyfish · from above, its bell is the ring around the four petals')}`,
    `<radialGradient id="bell" cx="0.45" cy="0.35" r="0.75"><stop offset="0" stop-color="${C.t700}" stop-opacity="0.95"/><stop offset="1" stop-color="${C.t950}" stop-opacity="0.9"/></radialGradient>
     <linearGradient id="tent" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="${C.teal}" stop-opacity="0.7"/><stop offset="1" stop-color="${C.teal}" stop-opacity="0"/></linearGradient>
     ${glow('halo', 40)}${glow('rim', 10)}`);
}

// ── 4 · Lume: a firefly that only lights up when something needs you ──────────────────────────
function lume() {
  const trail = Array.from({ length: 11 }, (_, i) => {
    const t = i / 10, x = 110 + t * 330, y = 830 - Math.sin(t * Math.PI * 0.9) * 210 - t * 160;
    return `<circle cx="${x}" cy="${y}" r="${3 + t * 4}" fill="${C.teal}" fill-opacity="${0.12 + t * 0.4}"/>`;
  }).join('');
  return svg('Lume', `
  ${trail}
  <circle cx="618" cy="540" r="230" fill="url(#light)"/>
  <!-- wings -->
  <ellipse cx="560" cy="300" rx="132" ry="58" transform="rotate(-32 560 300)" fill="${C.mint}" fill-opacity="0.13" stroke="${C.mint}" stroke-opacity="0.5" stroke-width="4"/>
  <ellipse cx="632" cy="330" rx="120" ry="50" transform="rotate(-8 632 330)" fill="${C.mint}" fill-opacity="0.10" stroke="${C.mint}" stroke-opacity="0.4" stroke-width="4"/>
  <!-- glowing tail: the ring -->
  <ellipse cx="628" cy="548" rx="108" ry="100" transform="rotate(-30 628 548)" fill="${C.teal}" filter="url(#bloom)" opacity="0.8"/>
  <ellipse cx="628" cy="548" rx="108" ry="100" transform="rotate(-30 628 548)" fill="url(#tail)"/>
  <path d="M556 494 Q600 530 640 610" stroke="${C.t600}" stroke-width="6" fill="none" opacity="0.5"/>
  <path d="M590 470 Q640 510 680 590" stroke="${C.t600}" stroke-width="6" fill="none" opacity="0.5"/>
  <!-- legs -->
  <path d="M470 500 l-36 52 M510 520 l-18 62 M550 520 l10 60" stroke="${C.n500}" stroke-width="8" stroke-linecap="round" fill="none"/>
  <!-- body and head -->
  <ellipse cx="518" cy="452" rx="92" ry="78" transform="rotate(-30 518 452)" fill="${C.n800}"/>
  <circle cx="440" cy="410" r="96" fill="${C.n900}" stroke="${C.t500}" stroke-width="6"/>
  <!-- antennae -->
  <path d="M410 322 Q380 240 330 214" stroke="${C.n400}" stroke-width="7" fill="none" stroke-linecap="round"/>
  <path d="M458 318 Q470 236 440 186" stroke="${C.n400}" stroke-width="7" fill="none" stroke-linecap="round"/>
  <circle cx="330" cy="214" r="11" fill="${C.teal}"/><circle cx="440" cy="186" r="11" fill="${C.teal}"/>
  <!-- face -->
  <ellipse cx="404" cy="404" rx="24" ry="28" fill="${C.mint50}"/><ellipse cx="470" cy="404" rx="24" ry="28" fill="${C.mint50}"/>
  <circle cx="398" cy="410" r="12" fill="${C.bg}"/><circle cx="464" cy="410" r="12" fill="${C.bg}"/>
  <circle cx="394" cy="404" r="4" fill="${C.mint50}"/><circle cx="460" cy="404" r="4" fill="${C.mint50}"/>
  <path d="M420 458 Q436 470 452 458" stroke="${C.mint}" stroke-width="5" fill="none" stroke-linecap="round"/>
  ${caption('Lume', 'a firefly · dark while things run, it glows when something needs you')}`,
    `<radialGradient id="light"><stop offset="0" stop-color="${C.teal}" stop-opacity="0.32"/><stop offset="0.55" stop-color="${C.teal}" stop-opacity="0.08"/><stop offset="1" stop-color="${C.teal}" stop-opacity="0"/></radialGradient>
     <radialGradient id="tail" cx="0.4" cy="0.35" r="0.7"><stop offset="0" stop-color="${C.mint50}"/><stop offset="0.35" stop-color="${C.teal}"/><stop offset="1" stop-color="${C.t400}"/></radialGradient>
     ${glow('bloom', 34)}`);
}

// ── 5 · Cairn: stacked stones, each a layer; the top one leads, two pebbles help ──────────────
function cairn() {
  const ground = Array.from({ length: 30 }, (_, i) => `<circle cx="${140 + i * 25}" cy="842" r="2.5" fill="${C.n700}"/>`).join('');
  return svg('Cairn', `
  ${ground}
  <ellipse cx="512" cy="836" rx="300" ry="18" fill="#000" opacity="0.6"/>
  <!-- bottom stone -->
  <path d="M262 770 C250 700 340 660 520 662 C690 664 780 700 768 770 C760 830 650 840 512 840 C370 840 270 830 262 770Z" fill="url(#s1)"/>
  <path d="M300 700 C360 676 460 670 540 672" stroke="${C.t600}" stroke-width="6" fill="none" stroke-linecap="round" opacity="0.6"/>
  <!-- middle stone -->
  <path d="M338 600 C334 540 410 512 512 514 C624 516 692 544 684 604 C678 652 600 666 506 666 C410 666 342 650 338 600Z" fill="url(#s2)"/>
  <path d="M372 548 C420 528 480 524 540 526" stroke="${C.t300}" stroke-width="6" fill="none" stroke-linecap="round" opacity="0.55"/>
  <!-- top stone, the lead -->
  <path d="M398 432 C396 360 450 326 520 328 C596 330 640 366 634 434 C630 490 580 516 514 516 C446 516 400 490 398 432Z" fill="url(#s3)"/>
  <path d="M434 372 C462 350 500 344 540 348" stroke="${C.mint50}" stroke-width="7" fill="none" stroke-linecap="round" opacity="0.7"/>
  <ellipse cx="488" cy="430" rx="13" ry="17" fill="${C.bg}"/><ellipse cx="552" cy="430" rx="13" ry="17" fill="${C.bg}"/>
  <circle cx="492" cy="424" r="4.5" fill="${C.mint50}"/><circle cx="556" cy="424" r="4.5" fill="${C.mint50}"/>
  <path d="M502 466 Q520 480 538 466" stroke="${C.bg}" stroke-width="6" fill="none" stroke-linecap="round"/>
  <!-- the picolayer star, as a spark above it -->
  <path d="M520 214 C525 250 534 259 570 264 C534 269 525 278 520 314 C515 278 506 269 470 264 C506 259 515 250 520 214Z" fill="${C.teal}" filter="url(#spark)" opacity="0.7"/>
  <path d="M520 214 C525 250 534 259 570 264 C534 269 525 278 520 314 C515 278 506 269 470 264 C506 259 515 250 520 214Z" fill="${C.mint50}"/>
  <!-- helper pebbles -->
  <ellipse cx="200" cy="812" rx="52" ry="36" fill="${C.t700}"/>
  <circle cx="188" cy="806" r="5" fill="${C.bg}"/><circle cx="212" cy="806" r="5" fill="${C.bg}"/>
  <ellipse cx="836" cy="816" rx="44" ry="30" fill="${C.t700}"/>
  <circle cx="826" cy="811" r="4.5" fill="${C.bg}"/><circle cx="846" cy="811" r="4.5" fill="${C.bg}"/>
  ${caption('Cairn', 'stacked stones · each one a layer, the top one leads, the pebbles help')}`,
    `<linearGradient id="s1" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="${C.t800}"/><stop offset="1" stop-color="${C.t950}"/></linearGradient>
     <linearGradient id="s2" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="${C.t500}"/><stop offset="1" stop-color="${C.t700}"/></linearGradient>
     <linearGradient id="s3" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="${C.teal}"/><stop offset="1" stop-color="${C.t400}"/></linearGradient>
     ${glow('spark', 14)}`);
}

// ── 6 · Wink: an elf owl, the smallest owl; one eye is the neon ring, the other winks ─────────
function wink() {
  const chevrons = [[470, 620], [554, 620], [512, 670], [428, 670], [596, 670], [470, 720], [554, 720]]
    .map(([x, y]) => `<path d="M${x - 22} ${y - 10} L${x} ${y + 8} L${x + 22} ${y - 10}" stroke="${C.t800}" stroke-width="7" fill="none" stroke-linecap="round" stroke-linejoin="round"/>`).join('');
  return svg('Wink', `
  <circle cx="820" cy="190" r="60" fill="${C.mint}" opacity="0.08"/><circle cx="820" cy="190" r="34" fill="${C.mint}" opacity="0.14"/>
  <!-- branch -->
  <path d="M90 806 C300 790 700 796 934 812" stroke="${C.n700}" stroke-width="22" stroke-linecap="round" fill="none"/>
  <path d="M760 800 C800 760 850 748 900 750 C860 770 820 790 790 806Z" fill="${C.t800}"/>
  <!-- body -->
  <path d="M512 250 C660 250 720 380 716 520 C712 690 630 790 512 790 C394 790 312 690 308 520 C304 380 364 250 512 250Z" fill="#142a25"/>
  <!-- ear tufts -->
  <path d="M372 312 L366 252 L428 286Z" fill="#142a25"/><path d="M652 312 L658 252 L596 286Z" fill="#142a25"/>
  <!-- wings -->
  <path d="M318 470 C280 560 300 690 380 760 C360 660 360 560 360 470Z" fill="${C.n900}"/>
  <path d="M706 470 C744 560 724 690 644 760 C664 660 664 560 664 470Z" fill="${C.n900}"/>
  <!-- belly -->
  <ellipse cx="512" cy="660" rx="150" ry="120" fill="#16231f"/>
  ${chevrons}
  <!-- face disk -->
  <circle cx="432" cy="440" r="104" fill="#14231f"/><circle cx="592" cy="440" r="104" fill="#14231f"/>
  <!-- left eye: the neon ring -->
  <circle cx="432" cy="440" r="66" fill="none" stroke="${C.teal}" stroke-width="26" opacity="0.6" filter="url(#ring)"/>
  <circle cx="432" cy="440" r="66" fill="${C.bg}" stroke="${C.teal}" stroke-width="22"/>
  <circle cx="440" cy="446" r="30" fill="#000"/><circle cx="426" cy="430" r="9" fill="${C.mint50}"/>
  <!-- right eye: winking -->
  <path d="M532 448 Q592 404 652 448" stroke="${C.teal}" stroke-width="20" fill="none" stroke-linecap="round"/>
  <!-- beak -->
  <path d="M496 498 L528 498 L512 540Z" fill="${C.t300}"/>
  <!-- feet -->
  <path d="M452 786 v26 M470 788 v26 M554 788 v26 M572 786 v26" stroke="${C.t400}" stroke-width="10" stroke-linecap="round"/>
  ${caption('Wink', 'an elf owl, the smallest owl · keeps watch at night, one eye is the ring')}`,
    glow('ring', 16));
}

// ── App icons: the three ideas that come out of today's marks, as icons ─────────────────────
// Pico is the shipped ring with a face; the petal crew is the picolayer mark with a face on the
// star; Moon's bell from above is the ring and the four petals together.
const iconSvg = (title, body, defs = '') => svg(`${title} as an app icon`, body, defs);
const face = (cx, cy, k, ink = C.bg) => `
  <ellipse cx="${cx - 26 * k}" cy="${cy}" rx="${10 * k}" ry="${13 * k}" fill="${ink}"/><ellipse cx="${cx + 26 * k}" cy="${cy}" rx="${10 * k}" ry="${13 * k}" fill="${ink}"/>
  <path d="M${cx - 12 * k} ${cy + 24 * k} Q${cx} ${cy + 34 * k} ${cx + 12 * k} ${cy + 24 * k}" stroke="${ink}" stroke-width="${5 * k}" fill="none" stroke-linecap="round"/>`;
const ICONS = [
  ['icon-pico', 'Pico', iconSvg('Pico', `<g shape-rendering="crispEdges">${cellsSvg(pico('idle'), 152, 152, 30)}</g>`)],
  ['icon-petal-crew', 'The petal crew', iconSvg('The petal crew', `
  ${PETALS.map(([d]) => `<path d="${d}" fill="${C.teal}"/>`).join('')}
  <path d="M512 392 C525 480 544 499 632 512 C544 525 525 544 512 632 C499 544 480 525 392 512 C480 499 499 480 512 392Z" fill="${C.mint50}"/>
  ${face(512, 504, 0.75)}`)],
  ['icon-moon', 'Moon', iconSvg('Moon', `
  <circle cx="512" cy="512" r="330" fill="url(#bellI)"/>
  <g transform="translate(512 512) scale(0.62) translate(-512 -512)">${PETALS.map(([d]) => `<path d="${d}" fill="${C.teal}" fill-opacity="0.7"/>`).join('')}</g>
  <circle cx="512" cy="512" r="330" fill="none" stroke="${C.teal}" stroke-width="48" opacity="0.5" filter="url(#rimI)"/>
  <circle cx="512" cy="512" r="330" fill="none" stroke="${C.teal}" stroke-width="40"/>
  ${face(512, 504, 1.25, C.mint50)}`,
    `<radialGradient id="bellI" cx="0.45" cy="0.35" r="0.75"><stop offset="0" stop-color="${C.t800}"/><stop offset="1" stop-color="${C.t950}"/></radialGradient>${glow('rimI', 22)}`)],
];

const SKETCHES = [
  ['1-pico', picoSvg],
  ['2-petal-crew', petalCrew()],
  ['3-moon', moon()],
  ['4-lume', lume()],
  ['5-cairn', cairn()],
  ['6-wink', wink()],
];

// ── Render ────────────────────────────────────────────────────────────────────────────────────
function shoot(html, out, w, h) {
  mkdirSync(TMP, { recursive: true });
  const page = join(TMP, 'page.html');
  writeFileSync(page, html);
  execFileSync(CHROME, ['--headless=new', '--disable-gpu', '--hide-scrollbars', '--force-device-scale-factor=1',
    `--user-data-dir=${join(TMP, 'profile')}`, '--virtual-time-budget=4000', `--window-size=${w},${h}`,
    `--screenshot=${out}`, pathToFileURL(page).href], { stdio: 'ignore' });
}

for (const dir of ['svg', 'png', 'menubar']) { rmSync(join(ROOT, dir), { recursive: true, force: true }); mkdirSync(join(ROOT, dir)); }
// Pico's two extra sheets render like the sketches but stay out of the overview.
const PICO_SHEETS = [['8-pico-menu-bar', menuBarSheet()], ['9-pico-dynamic-island', islandSheet()]];
for (const [id, s] of [...SKETCHES, ...PICO_SHEETS]) {
  const file = join(ROOT, 'svg', `${id}.svg`);
  writeFileSync(file, s);
  shoot(`<html><body style="margin:0"><img src="${pathToFileURL(file).href}" width="1024" height="1024" style="display:block"></body></html>`,
    join(ROOT, 'png', `${id}.png`), 1024, 1024);
}
writeFileSync(join(ROOT, 'svg', 'pico-working-animated.svg'), spinSvg());
// Pico's menu-bar template images, every pose at 16 and 18 pt, @1x and @2x. The "Template" suffix
// is what tells AppKit to treat them as template images.
for (const size of [16, 18]) for (const [pose] of MB_POSES) for (const scale of [1, 2])
  writeFileSync(join(ROOT, 'menubar', `pico-${pose}-${size}Template${scale > 1 ? '@2x' : ''}.png`), templatePng(size, pose, scale));
// The three icons under the macOS / iOS squircle, at 240 and at Dock (64) and menu bar (32, 16) sizes.
for (const [id, , s] of ICONS) writeFileSync(join(ROOT, 'svg', `${id}.svg`), s);
const radius = (px) => `${(px * 0.2237).toFixed(1)}px`;
const iconCol = ([id, name]) => {
  const src = pathToFileURL(join(ROOT, 'svg', id + '.svg')).href;
  return `<figure><img src="${src}" width="240" height="240" style="border-radius:${radius(240)}">
    <div class="small">${[64, 32, 16].map((px) => `<img src="${src}" width="${px}" height="${px}" style="border-radius:${radius(px)}">`).join('')}</div>
    <figcaption>${name}</figcaption></figure>`;
};
shoot(`<html><head><style>
  body{margin:0;background:${C.bg};width:1024px;height:1024px;display:flex;flex-direction:column;align-items:center;justify-content:center;font-family:Inter,-apple-system,sans-serif}
  h1{color:${C.mint50};font-size:34px;font-weight:600;letter-spacing:-0.5px;margin:0 0 8px}
  p{color:${C.n400};font-size:22px;margin:0 0 64px}
  .row{display:flex;gap:72px}
  figure{margin:0;display:flex;flex-direction:column;align-items:center;gap:28px}
  .small{display:flex;align-items:center;gap:18px;height:64px}
  figcaption{color:${C.n400};font-size:22px}
  .light{margin-top:56px;background:${C.n100};padding:28px 48px;border-radius:24px;display:flex;gap:48px;align-items:center}
</style></head><body>
  <h1>As app icons</h1><p>the three ideas that grow out of today’s marks</p>
  <div class="row">${ICONS.map(iconCol).join('')}</div>
  <div class="light">${ICONS.map(([id]) => { const src = pathToFileURL(join(ROOT, 'svg', id + '.svg')).href;
    return [64, 32, 16].map((px) => `<img src="${src}" width="${px}" height="${px}" style="border-radius:${radius(px)}">`).join(''); }).join('<span style="width:24px"></span>')}</div>
</body></html>`, join(ROOT, 'png', '7-as-app-icons.png'), 1024, 1024);

// Overview: all six in a 3×2 grid.
const tiles = SKETCHES.map(([id]) => `<img src="${pathToFileURL(join(ROOT, 'svg', id + '.svg')).href}" width="600" height="600">`).join('');
shoot(`<html><body style="margin:0;background:${C.bg};display:grid;grid-template-columns:repeat(3,600px);gap:0">${tiles}</body></html>`,
  join(ROOT, 'png', '0-overview.png'), 1800, 1200);
console.log('wrote', SKETCHES.length, 'sketches, the overview, Pico’s', PICO_SHEETS.length, 'sheets and its menu-bar images to', ROOT);
