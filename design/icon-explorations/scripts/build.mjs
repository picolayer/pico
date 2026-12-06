// Builds the icon variants as SVG from the refined geometry (geometry.mjs) and
// the design system tokens (../tokens.json, made by tokens-from-design-system.ts).
//   bun scripts/build.mjs   →  ../svg/*.svg
import { readFileSync, writeFileSync, mkdirSync } from 'fs';
import { markPath, petalPaths, markExtent } from './geometry.mjs';

const T = JSON.parse(readFileSync(new URL('../tokens.json', import.meta.url)));
const B = T.brand, N = T.neutral;
const OUT = new URL('../svg/', import.meta.url);
mkdirSync(OUT, { recursive: true });

// The original avatar shows the mark at ~59% of the canvas; the variants keep it at 57%
// so shadows and glows have room inside a rounded mask.
const SIZE = 1024, C = 512;
const s = (SIZE * 0.57) / markExtent();
const mark = (dy = 0) => markPath({ cx: C, cy: C + dy, s });
const petals = (dy = 0) => petalPaths({ cx: C, cy: C + dy, s });

// The design system's "soft" shadow (lg), in UI pixels, scaled up for a 1024 icon.
// SVG has no shadow spread, so a negative spread becomes an erode of the alpha.
const K = 1.6;
function shadowFilter(id, layers) {
  const prims = layers.map((l, i) => {
    const [r, g, b] = l.rgb;
    const erode = l.spread < 0 ? `<feMorphology in="SourceAlpha" operator="erode" radius="${(-l.spread * K).toFixed(1)}" result="e${i}"/>` : '';
    return `${erode}<feGaussianBlur in="${erode ? `e${i}` : 'SourceAlpha'}" stdDeviation="${((l.blur * K) / 2).toFixed(1)}"/>` +
      `<feOffset dx="${l.x * K}" dy="${(l.y * K).toFixed(1)}" result="o${i}"/>` +
      `<feFlood flood-color="rgb(${r},${g},${b})" flood-opacity="${l.alpha}"/><feComposite in2="o${i}" operator="in" result="s${i}"/>`;
  }).join('\n      ');
  return `<filter id="${id}" filterUnits="userSpaceOnUse" x="0" y="0" width="${SIZE}" height="${SIZE}">
      ${prims}
      <feMerge>${layers.map((_, i) => `<feMergeNode in="s${i}"/>`).join('')}</feMerge>
    </filter>`;
}

// Light along the top inner edge and shade along the bottom one, inside the shape.
function bevelFilter(id, { hi, hiOpacity, lo, loOpacity, hiDepth = 6, loDepth = 10 }) {
  return `<filter id="${id}" x="-10%" y="-10%" width="120%" height="120%">
      <feOffset in="SourceAlpha" dy="${hiDepth}" result="down"/>
      <feGaussianBlur in="down" stdDeviation="${hiDepth / 2}" result="downb"/>
      <feComposite in="SourceAlpha" in2="downb" operator="out" result="top"/>
      <feFlood flood-color="${hi}" flood-opacity="${hiOpacity}"/><feComposite in2="top" operator="in" result="hi"/>
      <feOffset in="SourceAlpha" dy="${-loDepth}" result="up"/>
      <feGaussianBlur in="up" stdDeviation="${loDepth / 2}" result="upb"/>
      <feComposite in="SourceAlpha" in2="upb" operator="out" result="bottom"/>
      <feFlood flood-color="${lo}" flood-opacity="${loOpacity}"/><feComposite in2="bottom" operator="in" result="lo"/>
      <feMerge><feMergeNode in="SourceGraphic"/><feMergeNode in="hi"/><feMergeNode in="lo"/></feMerge>
    </filter>`;
}

const svg = (title, defs, body) => `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${SIZE} ${SIZE}" width="${SIZE}" height="${SIZE}">
  <title>${title}</title>
  <defs>
    ${defs}
  </defs>
  ${body}
</svg>
`;

const files = {};

// The refined mark alone, transparent, for reuse anywhere.
files['mark-refined.svg'] = svg('picolayer mark, refined geometry', '', `<path d="${mark()}" fill="${B[400]}"/>`);

// (a) Refined flat: the same mark, rounded tips and smoother curves, on the brand-tinted near-black.
files['a-refined.svg'] = svg('picolayer: refined', '',
  `<rect width="${SIZE}" height="${SIZE}" fill="${N[950]}"/>
  <path d="${mark()}" fill="${B[400]}"/>`);

// (b) Soft depth: each petal lit from above, a soft bevel, and the design system's soft shadow.
{
  const dy = -8; // optical centre: the shadow pulls the eye down
  files['b-soft-depth.svg'] = svg('picolayer: soft depth',
    `<radialGradient id="bg" cx="0.5" cy="0.32" r="0.85">
      <stop offset="0" stop-color="${N[800]}"/>
      <stop offset="0.55" stop-color="${N[900]}"/>
      <stop offset="1" stop-color="${N[950]}"/>
    </radialGradient>
    <linearGradient id="petal" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0" stop-color="${B[300]}"/>
      <stop offset="0.42" stop-color="${B[400]}"/>
      <stop offset="1" stop-color="${B[600]}"/>
    </linearGradient>
    ${shadowFilter('shadow', T.shadows.dark.lg)}
    ${bevelFilter('bevel', { hi: B[50], hiOpacity: 0.55, lo: B[950], loOpacity: 0.35 })}`,
    `<rect width="${SIZE}" height="${SIZE}" fill="url(#bg)"/>
  <path d="${mark(dy)}" fill="#000" filter="url(#shadow)"/>
  <g filter="url(#bevel)">
    ${petals(dy).map((d) => `<path d="${d}" fill="url(#petal)"/>`).join('\n    ')}
  </g>`);
}

// (c) Frosted glass: brand light behind the mark, petals as frosted panes with a bright rim.
{
  // Light sits under each petal, so the four-point star in the middle stays dark and crisp.
  const o = 140; // a little outside each petal's centre, along the diagonals
  const glow = `<g>
      <circle cx="${C - o}" cy="${C - o}" r="110" fill="${B[300]}" opacity="0.85"/>
      <circle cx="${C + o}" cy="${C - o}" r="110" fill="${B[400]}" opacity="0.85"/>
      <circle cx="${C + o}" cy="${C + o}" r="110" fill="${B[500]}" opacity="0.85"/>
      <circle cx="${C - o}" cy="${C + o}" r="110" fill="${B[600]}" opacity="0.85"/>
    </g>`;
  files['c-frosted-glass.svg'] = svg('picolayer: frosted glass',
    `<linearGradient id="bg" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0" stop-color="${N[900]}"/>
      <stop offset="1" stop-color="${N[950]}"/>
    </linearGradient>
    <filter id="glowBlur" filterUnits="userSpaceOnUse" x="0" y="0" width="${SIZE}" height="${SIZE}"><feGaussianBlur stdDeviation="48"/></filter>
    <filter id="frost" filterUnits="userSpaceOnUse" x="0" y="0" width="${SIZE}" height="${SIZE}">
      <feGaussianBlur stdDeviation="40"/>
      <feColorMatrix type="matrix" values="1.1 0 0 0 0.02  0 1.1 0 0 0.04  0 0 1.1 0 0.03  0 0 0 1 0"/>
    </filter>
    <clipPath id="petals"><path d="${mark()}"/></clipPath>
    <linearGradient id="sheen" gradientUnits="userSpaceOnUse" x1="${C - 300}" y1="${C - 300}" x2="${C + 300}" y2="${C + 300}">
      <stop offset="0" stop-color="#fff" stop-opacity="0.34"/>
      <stop offset="0.5" stop-color="#fff" stop-opacity="0.08"/>
      <stop offset="1" stop-color="#fff" stop-opacity="0.02"/>
    </linearGradient>
    <linearGradient id="rim" gradientUnits="userSpaceOnUse" x1="${C - 300}" y1="${C - 300}" x2="${C + 300}" y2="${C + 300}">
      <stop offset="0" stop-color="${B[50]}" stop-opacity="0.95"/>
      <stop offset="0.5" stop-color="${B[50]}" stop-opacity="0.18"/>
      <stop offset="1" stop-color="${B[50]}" stop-opacity="0.5"/>
    </linearGradient>
    ${shadowFilter('shadow', T.shadows.dark.md)}
    <filter id="innerGlow" x="-10%" y="-10%" width="120%" height="120%">
      <feMorphology in="SourceAlpha" operator="erode" radius="10" result="in"/>
      <feGaussianBlur in="in" stdDeviation="12" result="inb"/>
      <feComposite in="SourceAlpha" in2="inb" operator="out" result="edge"/>
      <feFlood flood-color="#fff" flood-opacity="0.22"/><feComposite in2="edge" operator="in"/>
    </filter>`,
    `<rect width="${SIZE}" height="${SIZE}" fill="url(#bg)"/>
  <g filter="url(#glowBlur)">${glow}</g>
  <path d="${mark()}" fill="#000" filter="url(#shadow)"/>
  <g clip-path="url(#petals)">
    <rect width="${SIZE}" height="${SIZE}" fill="${N[900]}"/>
    <g filter="url(#frost)">${glow}</g>
    <rect width="${SIZE}" height="${SIZE}" fill="${B[400]}" opacity="0.5"/>
    <rect width="${SIZE}" height="${SIZE}" fill="url(#sheen)"/>
    <path d="${mark()}" fill="#fff" filter="url(#innerGlow)"/>
    <path d="${mark()}" fill="none" stroke="url(#rim)" stroke-width="5"/>
  </g>`);
}

// (d) Porcelain: the light twin. Brand-tinted off-white, petals lit from above, the light soft shadow.
{
  const dy = -8;
  files['d-porcelain.svg'] = svg('picolayer: porcelain',
    `<linearGradient id="bg" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0" stop-color="${N[50]}"/>
      <stop offset="1" stop-color="${N[200]}"/>
    </linearGradient>
    <linearGradient id="petal" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0" stop-color="${B[400]}"/>
      <stop offset="1" stop-color="${B[500]}"/>
    </linearGradient>
    ${shadowFilter('shadow', T.shadows.light.lg.map((l) => ({ ...l, rgb: [0, 51, 31], alpha: l.alpha * 1.6 })))}
    ${bevelFilter('bevel', { hi: '#ffffff', hiOpacity: 0.5, lo: B[800], loOpacity: 0.22 })}`,
    `<rect width="${SIZE}" height="${SIZE}" fill="url(#bg)"/>
  <path d="${mark(dy)}" fill="#000" filter="url(#shadow)"/>
  <g filter="url(#bevel)">
    ${petals(dy).map((d) => `<path d="${d}" fill="url(#petal)"/>`).join('\n    ')}
  </g>`);
}

for (const [name, body] of Object.entries(files)) writeFileSync(new URL(name, OUT), body);
console.log(Object.keys(files).join('\n'));
