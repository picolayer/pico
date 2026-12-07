// Every option, on two sheets: the circle (Pico's app icon as it ships, the bold neon ring) and the
// diamond (the picolayer mark: four petals around a four-point star). Each sheet is grouped in rows,
// and its options are numbered on from 1 after the sheet's letter: C1, C2… and D1, D2…. `file` names
// the PNG that scripts/export.mjs writes for each, after its number.
export const SHEETS = [
  {
    id: 'circle',
    prefix: 'C',
    title: 'Pico circle',
    blurb: 'the bold ring Pico ships today, in 3D, in pixels, on other faces, with a soft 3D fill in white, in black and in colour, on a blueprint for developer builds, and twelve experimental styles',
    groups: [
      {
        title: 'Today and 3D',
        items: [
          { id: 'circle-current', name: 'Circle (today)', note: 'Pico\'s app icon as it ships', file: 'circle-today-neon-ring-on-black' },
          { id: 'circle-3d', name: '3D circle', note: 'A lit teal torus, Big Sur style', file: '3d-teal-ring-on-black' },
          { id: 'circle-soft-bevel', name: 'Soft bevel circle', note: 'Today\'s ring with a soft bevel', file: 'soft-bevel-teal-ring-on-black' },
          { id: 'circle-3d-dark-teal', name: 'Dark 3D on teal', note: 'A glossy black torus on pico\'s teal', file: '3d-dark-ring-on-teal' },
          { id: 'circle-3d-dark-deep', name: 'Dark 3D on deeper teal', note: 'The same on a deeper teal', file: '3d-dark-ring-on-deeper-teal' },
        ],
      },
      {
        title: 'Pixel',
        items: [
          { id: 'circle-pixel-24', name: 'Pixel, 24px cells', note: 'The finest: 27 cells across', file: 'pixel-ring-24px-cells' },
          { id: 'circle-pixel-32', name: 'Pixel, 32px cells', note: '20 cells across', file: 'pixel-ring-32px-cells' },
          { id: 'circle-pixel-40', name: 'Pixel, 40px cells', note: '16 cells across', file: 'pixel-ring-40px-cells' },
          { id: 'circle-pixel-48', name: 'Pixel, 48px cells', note: '13 cells across, as before', file: 'pixel-ring-48px-cells' },
          { id: 'circle-pixel-64', name: 'Pixel, 64px cells', note: 'The coarsest: 10 cells across', file: 'pixel-ring-64px-cells' },
          { id: 'circle-pixel-soft-bevel', name: 'Pixel, soft bevel', note: '48px cells, raised', file: 'pixel-ring-48px-cells-soft-bevel' },
        ],
      },
      {
        title: 'On other faces',
        items: [
          { id: 'circle-on-deep-teal', name: 'On deep teal', note: 'Today\'s ring and glow', file: 'teal-ring-on-deep-teal' },
          { id: 'circle-on-navy', name: 'On midnight navy', note: 'Today\'s ring and glow', file: 'teal-ring-on-navy' },
          { id: 'circle-on-graphite', name: 'On graphite', note: 'Today\'s ring and glow', file: 'teal-ring-on-graphite' },
          { id: 'circle-on-plum', name: 'On plum', note: 'Today\'s ring and glow', file: 'teal-ring-on-plum' },
          { id: 'circle-on-paper', name: 'On paper', note: 'Raised, with a shadow for its edge', file: 'teal-ring-on-paper' },
        ],
      },
      {
        title: 'White 3D',
        items: [
          { id: 'circle-white-3d-lagoon', name: 'White 3D, lagoon', note: 'Teal turning to ocean blue', file: 'white-3d-ring-on-lagoon' },
          { id: 'circle-white-3d-petrol', name: 'White 3D, petrol', note: 'A deep blue-green teal', file: 'white-3d-ring-on-petrol' },
          { id: 'circle-white-3d-eucalyptus', name: 'White 3D, eucalyptus', note: 'A muted, grey-green teal', file: 'white-3d-ring-on-eucalyptus' },
          { id: 'circle-white-3d-pine', name: 'White 3D, pine', note: 'A deep green teal', file: 'white-3d-ring-on-pine' },
        ],
      },
      {
        title: 'Gradient',
        items: [
          { id: 'circle-gradient-sunset', name: 'Gradient, sunset', note: 'Violet, pink and orange', file: 'white-3d-ring-on-sunset-gradient' },
          { id: 'circle-gradient-aurora', name: 'Gradient, aurora', note: 'pico\'s teal into violet', file: 'white-3d-ring-on-aurora-gradient' },
          { id: 'circle-gradient-ocean', name: 'Gradient, ocean', note: 'Mint into blue', file: 'white-3d-ring-on-ocean-gradient' },
        ],
      },
      {
        // The white 3D rings' soft fill, in black.
        title: 'Black 3D',
        items: [
          { id: 'circle-black-3d-teal', name: 'Black 3D, teal', note: 'On pico\'s teal', file: 'black-3d-ring-on-teal' },
          { id: 'circle-black-3d-lagoon', name: 'Black 3D, lagoon', note: 'Teal turning to ocean blue', file: 'black-3d-ring-on-lagoon' },
          { id: 'circle-black-3d-eucalyptus', name: 'Black 3D, eucalyptus', note: 'A muted, grey-green teal', file: 'black-3d-ring-on-eucalyptus' },
          { id: 'circle-black-3d-sunset', name: 'Black 3D, sunset', note: 'Violet, pink and orange', file: 'black-3d-ring-on-sunset-gradient' },
          { id: 'circle-black-3d-aurora', name: 'Black 3D, aurora', note: 'pico\'s teal into violet', file: 'black-3d-ring-on-aurora-gradient' },
          { id: 'circle-black-3d-ocean', name: 'Black 3D, ocean', note: 'Mint into blue', file: 'black-3d-ring-on-ocean-gradient' },
          { id: 'circle-black-3d-white', name: 'Black 3D on white', note: 'A soft grey shadow', file: 'black-3d-ring-on-white' },
        ],
      },
      {
        // The same soft fill, in colour and in white, on black.
        title: 'Soft 3D on black',
        items: [
          { id: 'circle-teal-3d-black', name: 'Teal 3D on black', note: 'pico\'s teal, matte', file: 'teal-3d-ring-on-black' },
          { id: 'circle-aurora-3d-black', name: 'Aurora 3D on black', note: 'The ring in teal into violet', file: 'aurora-3d-ring-on-black' },
          { id: 'circle-sunset-3d-black', name: 'Sunset 3D on black', note: 'The ring in violet, pink, orange', file: 'sunset-3d-ring-on-black' },
          { id: 'circle-white-3d-black', name: 'White 3D on black', note: 'White, greying at the bottom', file: 'white-3d-ring-on-black' },
        ],
      },
      {
        // For developer builds, the way Apple marks its beta apps.
        title: 'Blueprint, for developer builds',
        items: [
          { id: 'circle-blueprint', name: 'Blueprint', note: 'The ring as a hatched line drawing', file: 'blueprint-ring-line-drawing' },
          { id: 'circle-blueprint-white-3d', name: 'Blueprint, white 3D', note: 'The white soft 3D ring', file: 'blueprint-white-3d-ring' },
          { id: 'circle-blueprint-neon', name: 'Blueprint, neon', note: 'Today\'s teal ring and glow', file: 'blueprint-neon-ring' },
          { id: 'circle-blueprint-teal', name: 'Teal blueprint', note: 'The line drawing in pico\'s colours', file: 'teal-blueprint-ring-line-drawing' },
        ],
      },
      {
        // Experimental: more styles to try, in materials.
        title: 'Experimental · materials',
        items: [
          { id: 'circle-glass', name: 'Liquid Glass', note: 'Glass over colour, as in macOS 26', file: 'experimental-liquid-glass-ring' },
          { id: 'circle-neon-tube', name: 'Neon tube', note: 'A real neon tube on a brick wall', file: 'experimental-neon-tube-ring' },
          { id: 'circle-metal', name: 'Machined metal', note: 'Turned aluminium, lit chamfers', file: 'experimental-machined-metal-ring' },
          { id: 'circle-clay', name: 'Clay', note: 'Puffy, matte, with a fine grain', file: 'experimental-clay-ring' },
          { id: 'circle-sticker', name: 'Sticker', note: 'Die-cut vinyl on a laptop lid', file: 'experimental-sticker-ring' },
        ],
      },
      {
        // Experimental: more styles to try, graphic.
        title: 'Experimental · graphic',
        items: [
          { id: 'circle-conic', name: 'Conic gradient', note: 'Teal round to violet and back', file: 'experimental-conic-gradient-ring' },
          { id: 'circle-segments', name: 'Segmented arcs', note: 'Pico\'s spinner as the icon', file: 'experimental-segmented-ring' },
          { id: 'circle-halftone', name: 'Halftone', note: 'The ring and its glow in dots', file: 'experimental-halftone-ring' },
          { id: 'circle-paper', name: 'Paper layers', note: 'Three cut paper rings, stacked', file: 'experimental-paper-layers-ring' },
          { id: 'circle-outline', name: 'Outline', note: 'The ring\'s two edges as lines', file: 'experimental-outline-ring' },
          { id: 'circle-crt', name: 'CRT phosphor', note: 'On a curved screen, scanlines', file: 'experimental-crt-ring' },
          { id: 'circle-eclipse', name: 'Eclipse', note: 'A corona, with a diamond ring', file: 'experimental-eclipse-ring' },
        ],
      },
    ],
  },
  {
    id: 'diamond',
    prefix: 'D',
    title: 'picolayer diamond',
    blurb: 'the picolayer mark, four petals around a four-point star: flat, in 3D, with a soft bevel and in pixels',
    groups: [
      {
        title: 'Flat and 3D',
        items: [
          { id: 'refined', name: 'Refined', note: 'The picolayer mark, flat teal', file: 'refined-flat-teal-mark-on-black' },
          { id: 'refined-3d', name: '3D refined', note: 'Bigger, spaced out, lit in 3D', file: '3d-refined-teal-mark-on-black' },
          { id: 'tile', name: 'Tile', note: 'Solid teal, the mark cut out', file: 'tile-black-mark-cut-out-of-teal' },
        ],
      },
      {
        title: 'Subtle 3D',
        items: [
          { id: 'soft', name: 'Soft', note: 'Soft gradient, faint edge light', file: 'soft-teal-mark-on-black' },
          { id: 'soft-bevel', name: 'Soft bevel', note: 'A gentle bevel, faint teal glow', file: 'soft-bevel-teal-mark-on-black' },
          { id: 'soft-bevel-white', name: 'White soft bevel', note: 'White mark on black', file: 'soft-bevel-white-mark-on-black' },
        ],
      },
      {
        title: 'Pixel',
        items: [
          { id: 'pixel', name: 'Pixel', note: 'The mark on a 32px grid', file: 'pixel-teal-mark-on-black' },
          { id: 'pixel-large', name: 'Pixel, large', note: '68% of the canvas, 36px grid', file: 'pixel-large-teal-mark-on-black' },
          { id: 'pixel-soft-bevel', name: 'Pixel, soft bevel', note: 'The large pixel mark, raised', file: 'pixel-large-soft-bevel-teal-mark-on-black' },
          { id: 'pixel-white', name: 'White pixel', note: 'The large pixel mark, white on black', file: 'pixel-large-white-mark-on-black' },
        ],
      },
    ],
  },
];
for (const sheet of SHEETS) {
  let n = 0;
  for (const g of sheet.groups) for (const v of g.items) Object.assign(v, { tag: `${sheet.prefix}${++n}`, sheet: sheet.id });
}
export const ALL = SHEETS.flatMap((s) => s.groups.flatMap((g) => g.items));
