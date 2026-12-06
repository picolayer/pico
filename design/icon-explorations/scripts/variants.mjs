// Every variant on the comparison sheet, in sheet order, grouped by row. The letters run on across
// the rows (a, b, c…). `file` names the PNG that scripts/export.mjs writes for each, after its letter.
export const GROUPS = [
  {
    title: 'Options so far',
    items: [
      { id: 'circle-current', name: 'Circle (today)', note: 'Pico\'s app icon as it ships', file: 'circle-today-neon-ring-on-black' },
      { id: 'refined', name: 'Refined', note: 'The picolayer mark, flat teal', file: 'refined-flat-teal-mark-on-black' },
      { id: 'refined-3d', name: '3D refined', note: 'Bigger, spaced out, lit in 3D', file: '3d-refined-teal-mark-on-black' },
      { id: 'circle-3d', name: '3D circle', note: 'A lit teal torus, Big Sur style', file: '3d-circle-teal-torus-on-black' },
      { id: 'tile', name: 'Tile', note: 'Solid teal, the mark cut out', file: 'tile-black-mark-cut-out-of-teal' },
      { id: 'pixel', name: 'Pixel', note: 'The mark on a 32px grid', file: 'pixel-teal-mark-on-black' },
      { id: 'circle-pixel', name: 'Pixel circle', note: 'Today\'s circle on a 48px grid', file: 'pixel-circle-teal-ring-on-black' },
    ],
  },
  {
    // The mark with only a little depth, after the Rex and Better Stack icons, and the soft bevel
    // on the circle and in white and black.
    title: 'Subtle 3D',
    items: [
      { id: 'soft', name: 'Soft', note: 'Soft gradient, faint edge light', file: 'soft-teal-mark-on-black' },
      { id: 'soft-bevel', name: 'Soft bevel', note: 'A gentle bevel, faint teal glow', file: 'soft-bevel-teal-mark-on-black' },
      { id: 'soft-deep', name: 'Soft, deep teal', note: 'On deep teal, shadow down-right', file: 'soft-teal-mark-on-deep-teal' },
      { id: 'soft-mint', name: 'Soft mint', note: 'Pale mint mark, Rex style', file: 'soft-mint-mark-on-deep-teal' },
      { id: 'circle-soft-bevel', name: 'Soft bevel circle', note: 'Today\'s ring with the soft bevel', file: 'soft-bevel-circle-teal-ring-on-black' },
      { id: 'soft-bevel-white', name: 'White soft bevel', note: 'White mark on black', file: 'soft-bevel-white-mark-on-black' },
      { id: 'soft-bevel-black', name: 'Black soft bevel', note: 'On the light theme\'s teal', file: 'soft-bevel-black-mark-on-light-theme-teal' },
    ],
  },
  {
    title: 'Pixel',
    items: [
      { id: 'pixel-large', name: 'Pixel, large', note: '68% of the canvas, 36px grid', file: 'pixel-large-teal-mark-on-black' },
      { id: 'pixel-soft-bevel', name: 'Pixel, soft bevel', note: 'The large pixel mark, raised', file: 'pixel-large-soft-bevel-teal-mark-on-black' },
      { id: 'circle-pixel-soft-bevel', name: 'Pixel circle, soft bevel', note: 'The pixel circle, raised', file: 'pixel-circle-soft-bevel-teal-ring-on-black' },
      { id: 'pixel-white', name: 'White pixel', note: 'The large pixel mark, white on black', file: 'pixel-large-white-mark-on-black' },
    ],
  },
  {
    // The tile with the mark in white, raised and bigger.
    title: 'White tile',
    items: [
      { id: 'tile-white-raised', name: 'White tile, raised', note: 'A little bevel and lift, 66%', file: 'white-tile-raised-white-mark-on-teal' },
      { id: 'tile-white-deep', name: 'White tile, deeper', note: 'Teal deepens at the bottom, 66%', file: 'white-tile-white-mark-on-deeper-teal' },
      { id: 'tile-white-large', name: 'White tile, large', note: 'Raised, 70% of the tile', file: 'white-tile-large-white-mark-on-teal' },
    ],
  },
];
let n = 0;
for (const g of GROUPS) for (const v of g.items) v.letter = String.fromCharCode(97 + n++);
export const ALL = GROUPS.flatMap((g) => g.items);
