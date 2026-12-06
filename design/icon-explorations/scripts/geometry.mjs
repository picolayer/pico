// The picolayer mark, rebuilt from parameters: four petals on the sides of a
// diamond, a straight outer edge each, a full inner curve, and the negative
// space between them a four-point star. Same layout as the original
// (originals/picolayer-mark.svg), but with rounded tips and a smoother curve.
//
// Each petal is drawn in a local frame: its straight edge on the x axis from
// -A to A, its curve bulging towards the centre (+y) up to H.

const f = (n) => +n.toFixed(2);

const lerp = (a, b, t) => [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];

function bez(b, t) {
  const m = 1 - t;
  return [
    m * m * m * b[0][0] + 3 * m * m * t * b[1][0] + 3 * m * t * t * b[2][0] + t * t * t * b[3][0],
    m * m * m * b[0][1] + 3 * m * m * t * b[1][1] + 3 * m * t * t * b[2][1] + t * t * t * b[3][1],
  ];
}

function split(b, t) {
  const p01 = lerp(b[0], b[1], t), p12 = lerp(b[1], b[2], t), p23 = lerp(b[2], b[3], t);
  const p012 = lerp(p01, p12, t), p123 = lerp(p12, p23, t);
  const p = lerp(p012, p123, t);
  return [[b[0], p01, p012, p], [p, p123, p23, b[3]]];
}

// Parameter at which the curve has run `len` from its start.
function tAtLength(b, len) {
  let prev = b[0], acc = 0;
  for (let i = 1; i <= 2000; i++) {
    const t = i / 2000, p = bez(b, t);
    acc += Math.hypot(p[0] - prev[0], p[1] - prev[1]);
    if (acc >= len) return t;
    prev = p;
  }
  return 1;
}

export const DEFAULTS = {
  A: 250,      // half the straight edge, to the virtual sharp corner
  H: 153,      // how far the curve reaches towards the centre
  D: 317.45,   // centre of the mark to the straight edge (as in the original)
  theta: 67,   // angle between the edge and the curve at the virtual corner
  s1: 64,      // pull of the curve out of the corner (smoothness at the tip)
  c: 0.76,     // where the flat top of the curve starts to fall (fraction of A)
  t1: 32,      // tip rounding: how far back along the straight edge
  t2: 48,      // tip rounding: how far along the curve
  k: 0.62,     // tip rounding: handle length (0.55 ≈ circular, higher = softer)
};

// One petal (local frame) as a list of path commands.
export function petalLocal(p = DEFAULTS) {
  const { A, H, theta, s1, c, t1, t2, k } = { ...DEFAULTS, ...p };
  const th = (theta * Math.PI) / 180;
  const K = [A, 0];
  const inner = [K, [A - s1 * Math.cos(th), s1 * Math.sin(th)], [c * A, H], [0, H]];
  const t0 = tAtLength(inner, t2);
  const [, rest] = split(inner, t0);
  const Q = rest[0];
  const tan = [rest[1][0] - Q[0], rest[1][1] - Q[1]];
  const tl = Math.hypot(...tan);
  const T = [tan[0] / tl, tan[1] / tl];
  const C0 = [A - t1, 0];
  const fil = [C0, [C0[0] + t1 * k, 0], [Q[0] - T[0] * t2 * k, Q[1] - T[1] * t2 * k], Q];
  const mx = (pt) => [-pt[0], pt[1]];
  // straight edge → right tip → curve to the top → mirrored back down → left tip
  return [
    ['M', [-C0[0], 0]],
    ['L', C0],
    ['C', fil[1], fil[2], fil[3]],
    ['C', rest[1], rest[2], rest[3]],
    ['C', mx(rest[2]), mx(rest[1]), mx(rest[0])],
    ['C', mx(fil[2]), mx(fil[1]), mx(fil[0])],
    ['Z'],
  ];
}

// All four petals placed around (cx, cy) at scale s, as one path string.
export function markPath(opts = {}) {
  return petalPaths(opts).join('');
}

// The four petals as separate path strings: top-left, top-right, bottom-right, bottom-left.
export function petalPaths({ cx = 512, cy = 512, s = 1, ...p } = {}) {
  const P = { ...DEFAULTS, ...p };
  const cmds = petalLocal(P);
  const r = Math.SQRT1_2;
  const out = [];
  // Each petal: its local x along the edge, local y towards the centre.
  // Top-left edge: u = (1,-1)/√2, n = (1,1)/√2; the rest are 90° turns of it.
  for (let i = 0; i < 4; i++) {
    const a = (i * Math.PI) / 2, ca = Math.cos(a), sa = Math.sin(a);
    const rot = (v) => [v[0] * ca - v[1] * sa, v[0] * sa + v[1] * ca];
    const u = rot([r, -r]), n = rot([r, r]);
    const g = ([x, y]) => [cx + s * (x * u[0] + (y - P.D) * n[0]), cy + s * (x * u[1] + (y - P.D) * n[1])];
    let d = '';
    for (const [op, ...pts] of cmds) {
      d += op + pts.map((pt) => g(pt).map(f).join(' ')).join(' ');
    }
    out.push(d);
  }
  return out;
}

// Width of the mark at scale 1 (sampled), to size it on a canvas.
export function markExtent(p = {}) {
  const P = { ...DEFAULTS, ...p };
  const cmds = petalLocal(P);
  const r = Math.SQRT1_2;
  let max = 0, cur = null;
  for (const [op, ...pts] of cmds) {
    if (op === 'M' || op === 'L') cur = pts[0];
    if (op === 'C') {
      const b = [cur, ...pts];
      for (let i = 0; i <= 50; i++) {
        const [x, y] = bez(b, i / 50);
        // distance from the centre along the x axis, for the top-left petal
        max = Math.max(max, Math.abs(x * r + (y - P.D) * r), Math.abs(-x * r + (y - P.D) * r));
      }
      cur = pts[2];
    }
  }
  return 2 * max;
}

// The original mark's path, centred on (cx, cy) and scaled to `width`.
// Its own centre is (499.5, 500.5) and it is 791 wide in its 1000 box.
export const ORIGINAL_D = [
  'M104 447.054L446.054 105L466.581 125.527C466.581 125.527 523.14 241.698 381.919 382.919C240.697 524.141 124.527 467.582 124.527 467.582L104 447.054Z',
  'M895 553.946L552.946 896L532.419 875.473C532.419 875.473 475.859 759.302 617.081 618.081C758.303 476.859 874.473 533.418 874.473 533.418L895 553.946Z',
  'M552.946 105L895 447.054L874.473 467.581C874.473 467.581 758.302 524.14 617.081 382.919C475.859 241.697 532.418 125.527 532.418 125.527L552.946 105Z',
  'M446.054 896L104 553.946L124.527 533.419C124.527 533.419 240.697 476.86 381.919 618.081C523.14 759.303 466.581 875.473 466.581 875.473L446.054 896Z',
].join('');
export const ORIGINAL_CENTRE = [499.5, 500.5];
export const ORIGINAL_WIDTH = 791;

// The four petals as polygons (each a list of [x, y]), curves flattened into `steps` segments,
// for sampling the mark onto a grid.
export function petalPolygons({ cx = 512, cy = 512, s = 1, steps = 24, ...p } = {}) {
  const P = { ...DEFAULTS, ...p };
  const cmds = petalLocal(P);
  const local = [];
  let cur = null;
  for (const [op, ...pts] of cmds) {
    if (op === 'M' || op === 'L') { cur = pts[0]; local.push(cur); }
    if (op === 'C') {
      const b = [cur, ...pts];
      for (let i = 1; i <= steps; i++) local.push(bez(b, i / steps));
      cur = pts[2];
    }
  }
  const r = Math.SQRT1_2;
  const out = [];
  for (let i = 0; i < 4; i++) {
    const a = (i * Math.PI) / 2, ca = Math.cos(a), sa = Math.sin(a);
    const rot = (v) => [v[0] * ca - v[1] * sa, v[0] * sa + v[1] * ca];
    const u = rot([r, -r]), n = rot([r, r]);
    out.push(local.map(([x, y]) => [cx + s * (x * u[0] + (y - P.D) * n[0]), cy + s * (x * u[1] + (y - P.D) * n[1])]));
  }
  return out;
}

// The four-point star the petals leave between them, on its own: four concave sides, each passing
// through the top of a petal's inner curve (D − H from the centre), with points on the axes.
// `reach` places the points, as a fraction of the distance from the centre to the diamond's corner
// (where the gaps between the petals end).
export function starPath({ cx = 512, cy = 512, s = 1, reach = 1, ...p } = {}) {
  const P = { ...DEFAULTS, ...p };
  const R = P.D * Math.SQRT2 * s * reach;
  // A symmetric cubic from one point to the next, its handles pulled a fraction `a` of the way to
  // the centre, crosses the diagonal at R/√2 · (1 − 3a/4): solve that for D − H.
  const a = (4 / 3) * (1 - ((P.D - P.H) * s * Math.SQRT2) / R);
  const pts = [[0, -R], [R, 0], [0, R], [-R, 0]].map(([x, y]) => [cx + x, cy + y]);
  const pull = (q) => [q[0] + (cx - q[0]) * a, q[1] + (cy - q[1]) * a];
  const pt = (q) => q.map(f).join(' ');
  let d = 'M' + pt(pts[0]);
  for (let i = 0; i < 4; i++) {
    const p1 = pts[i], p2 = pts[(i + 1) % 4];
    d += 'C' + pt(pull(p1)) + ' ' + pt(pull(p2)) + ' ' + pt(p2);
  }
  return d + 'Z';
}
