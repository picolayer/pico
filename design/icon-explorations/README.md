# picolayer icon explorations

Pico's icon options, on two sheets, one for each logo:

- **The circle** (`circle.png`, C1–C50): the bold neon ring Pico ships as its app icon today, in 3D, in pixels at five cell sizes, on other faces, and with a soft 3D fill: in white on teals, greens and gradients, in black on the same and on white, and in colour and in white on black. C35–C38 put it on a blueprint, for developer builds, and C39–C50 are twelve experimental styles. Pico, the mascot, is this ring with a face (`docs/design/mascot.md`).
- **The diamond** (`diamond.png`, D1–D10): the picolayer mark, four petals on the sides of a diamond with a four-point star in the gap between them: flat, in 3D, with a soft bevel and in pixels.

## Shipped

These ship with the Mac and iPhone apps (Settings → Appearance → App icon), each in the accent or a colour of its own, drawn by `ui/src/lib/icons/art.ts` on `main`:

| In the app | From | Colours |
|---|---|---|
| **Soft 3D**: Pico's own icon and the main logo | C31 (C32–C34) | any accent, white, or the aurora, sunset or ocean gradient |
| Classic | C1 | any accent |
| 3D | C2 | any accent |
| Bevel | C3 | any accent |
| Pixel | C11 | any accent |
| White 3D | C17–C23 | its tile in any accent (the light theme's shade, which white reads on), or a gradient |
| Neon tube | C40 | any accent |
| Metal | C41 | its own |
| Halftone | C46 | any accent |
| CRT | C49 | any accent |
| Eclipse | C50 | any accent |
| Blueprint | C35 | its own |
| **Blueprint 3D**: a developer build's own (not released through GitHub; the iPhone's Debug builds) | C36 | its own |
| Pico, Pico 3D, Pico tile: the mascot as an icon (`docs/design/mascot.md`) | new | any accent (Pico 3D: white too) |

Everything else here stays as a record of what was tried. The GitHub org's avatar is still the old mark: it can only be changed by hand (upload `png/circle-teal-3d-black/circle-teal-3d-black-1024.png`).

![The circle](circle.png)

![The diamond](diamond.png)

## Colour

The colour is pico's teal **`#00F0C8`**, exactly as the apps ship it:

- `--accent` / `--neon` in `ui/src/app.css` (the dark theme, and the default accent).
- The dark appearance of `AccentColor` in the iPhone's asset catalog.
- `phone/scripts/icon.swift`, which draws the iPhone icon.

The light theme's teal, **`#0E9682`**, is used only for `mark-refined-light.svg`, the transparent mark for light pages.

`scripts/tokens-from-design-system.ts` builds the ramp and neutrals around `#00F0C8` with the design system builder (`~/Developer/design-systems`). Two notes on how it's used:

- The builder puts `#00F0C8` at step 200, because it is a light colour. So `build.mjs` pins the exact value as a constant and takes only the darker steps from the ramp.
- Near-black is the teal-tinted neutral 950, `#050C0A`.

The coloured tiles (C17–C20, C24–C26) and the gradients (C21–C23, C27–C29, C32–C33) bring in colours of their own, listed with them below.

## Every option

All icons are 1024×1024 full-bleed squares, so they work as the GitHub avatar and under any rounded mask. Each has an SVG source in `svg/` and PNGs in `png/<id>/` at 1024, 512, 256, 180, 128, 64, 32 and 16. The list of options, their names and their numbers is `scripts/variants.mjs`; `scripts/build.mjs` draws them.

Each sheet shows every icon at 240px, then at 64 (Dock), 32 and 16px (menu bar, tabs) under the squircle, and at 48px in a circle, the way X shows an avatar in the timeline. Each row has a dark band (pico's black) and a light band.

Dropped in this round: the soft mark on deep teal and the soft mint mark (Rex style), the black soft bevel mark on the light theme's teal, and the three white tiles (the mark raised in white on the bright teal). Dropped before: the flat white tile, and the layers and spark directions.

### The circle

**Today and 3D**

| | Option | Idea | Fed by |
|---|---|---|---|
| C1 | **Circle, today** (`circle-current`) | Pico's app icon as it ships (`ui/src-tauri/icons/icon.svg`): black, with the neon ring by the prompt and its glow. The shipped file draws its own rounded face on macOS's 824 grid; here it is scaled to full bleed, as the iPhone's icon already is (`phone/scripts/icon.swift`), so it sits under the same mask as the rest. Here for comparison, unchanged. | — |
| C2 | **3D circle** (`circle-3d`) | Today's ring as a solid teal torus, the way macOS and iOS icons have looked since Big Sur. It is lit from above: a lighter top and darker underside, rounded shading across the tube, one soft highlight on the upper left, a shadow cast onto a near-black face (as dark as today's circle), and a faint teal light spilling around it. | macOS / iOS Big Sur+ app icons |
| C3 | **Soft bevel circle** (`circle-soft-bevel`) | Today's ring, at the size it ships, with the diamond's soft bevel (D5): the teal gradient, a light along the edges that face up (the top of the ring and the bottom of the hole), a shade along the ones that face down, a soft shadow and a faint teal light. | Rex, Better Stack |
| C4 | **Dark 3D on teal** (`circle-3d-dark-teal`) | The colours flipped: the 3D torus in glossy near-black on pico's teal. Its shadow is a deep teal on the face, it catches a teal light along its lower edge, and its highlight is brighter than the teal one's, as black shows a highlight more. | C2, Tile (D3) |
| C5 | **Dark 3D on deeper teal** (`circle-3d-dark-deep`) | C4 on a deeper teal (`#38DDBB` to `#00846D`), for more weight and less glare. | C4 |

**Pixel**

The ring sampled onto a grid of square cells, offset half a cell so the circle comes out symmetric. The teal steps down a little on every row, and a dim glow of cells (one cell deep at 48px, more and fading at smaller cells) stands in for the neon glow; the hole stays dark. Each cell size gets the band of the ring (from about 200 to 320px out from the centre; the shipped ring runs 204–318) that comes out with no lone cells or notches and the most even thickness all round, found by a search over the band's edges.

| | Option | Idea |
|---|---|---|
| C6 | **Pixel, 24px cells** (`circle-pixel-24`) | The finest grid: about 27 cells across the ring, so it reads as a round ring with a fine staircase edge. |
| C7 | **Pixel, 32px cells** (`circle-pixel-32`) | About 20 cells across. |
| C8 | **Pixel, 40px cells** (`circle-pixel-40`) | About 16 cells across. The ring starts to read as an octagon. |
| C9 | **Pixel, 48px cells** (`circle-pixel-48`) | About 13 cells across, three cells thick all round: the pixel circle from before. |
| C10 | **Pixel, 64px cells** (`circle-pixel-64`) | The coarsest: about 10 cells across. It reads as a rounded square, very bold at small sizes. |
| C11 | **Pixel, soft bevel** (`circle-pixel-soft-bevel`) | C9 raised with the soft bevel: each step of the staircase catches the light on top and the shade underneath. Its dim cells stay as the glow. |

**On other faces**

Today's ring, flat teal with its glow, as it ships, on faces other than black, each a touch lighter at the top.

| | Option | Face |
|---|---|---|
| C12 | **On deep teal** (`circle-on-deep-teal`) | `#0D4A40` to `#03211C`, the glow a little softer. |
| C13 | **On midnight navy** (`circle-on-navy`) | `#1B2747` to `#0A1022`. |
| C14 | **On graphite** (`circle-on-graphite`) | `#3B3F46` to `#1D1F24`, a warm dark grey. |
| C15 | **On plum** (`circle-on-plum`) | `#33204A` to `#170D24`. |
| C16 | **On paper** (`circle-on-paper`) | A warm off-white, `#FBFAF6` to `#EBE7DC`. pico's bright teal is too pale to read on it, so the ring is raised with the soft bevel and a soft shadow instead of the glow. |

**White 3D**

The ring with the **soft 3D fill** (`softTorus()` in `build.mjs`): a torus with no gloss, shaded across its tube in its face's deepest colour, a little light along its crest, a rim of light along its lower right, and a soft shadow under it in that same deep colour. Here in white on a coloured tile, lighter at the top left and deeper at the bottom, after the Orca app icon (a glossy white mark on a blue tile). The colours are teals and greens away from the bright, saturated greens that money apps use (Robinhood, Cash App, Chime). The white is tinted by its tile in the shade.

| | Option | Tile |
|---|---|---|
| C17 | **White 3D, lagoon** (`circle-white-3d-lagoon`) | A bright teal turning to ocean blue, `#2FD6C6` to `#0B7896`. |
| C18 | **White 3D, petrol** (`circle-white-3d-petrol`) | A deep blue-green teal, `#1F8F93` to `#0A4A55`. |
| C19 | **White 3D, eucalyptus** (`circle-white-3d-eucalyptus`) | A muted grey-green teal, `#86C2AD` to `#3C7A68`. |
| C20 | **White 3D, pine** (`circle-white-3d-pine`) | A deep green teal, `#2F7D6A` to `#0F3B32`. |

**Gradient**

The white soft torus on a tile of colours that run into each other, after a gradient app icon (violet into pink into orange, with a pale mark shaded in the tile's colours). SVG has no mesh gradient, so a diagonal gradient is layered with two soft patches of colour and a light at the top left.

| | Option | Colours |
|---|---|---|
| C21 | **Gradient, sunset** (`circle-gradient-sunset`) | The reference's own: violet `#9B7BFF`, pink `#F06FC0`, orange `#FF9A5C`. |
| C22 | **Gradient, aurora** (`circle-gradient-aurora`) | pico's teal into violet: `#2FF0CF`, `#3FA9E8`, `#7B5CF0`. |
| C23 | **Gradient, ocean** (`circle-gradient-ocean`) | Mint into blue: `#7CF2D6`, `#27B8C9`, `#2D63E0`. |

**Black 3D**

The soft 3D fill in black, matte. As the white ring is brightest at its top, the black one is lit grey at its top and falls to black; its edges go to pure black, only a faint light runs along its crest (more reads as a grey stripe, like a tyre), and the rim catches the tile's light. Its shadow is the tile's deepest colour, as the white ring's is. On the lighter tiles and the gradients: the deep petrol and pine are too dark for it.

| | Option | Face |
|---|---|---|
| C24 | **Black 3D, teal** (`circle-black-3d-teal`) | pico's teal, `#5CF7DD` to `#00B896`. |
| C25 | **Black 3D, lagoon** (`circle-black-3d-lagoon`) | Lagoon, as C17. |
| C26 | **Black 3D, eucalyptus** (`circle-black-3d-eucalyptus`) | Eucalyptus, as C19. |
| C27 | **Black 3D, sunset** (`circle-black-3d-sunset`) | The sunset gradient, as C21. |
| C28 | **Black 3D, aurora** (`circle-black-3d-aurora`) | The aurora gradient, as C22. |
| C29 | **Black 3D, ocean** (`circle-black-3d-ocean`) | The ocean gradient, as C23. |
| C30 | **Black 3D on white** (`circle-black-3d-white`) | White, greying a little towards the bottom right, with a soft grey shadow. |

**Soft 3D on black**

The soft 3D fill in colour and in white on black. The black face is lifted a little towards the top left, as today's icon is, so the shadow under the ring still shows.

| | Option | Ring |
|---|---|---|
| C31 | **Teal 3D on black** (`circle-teal-3d-black`) | pico's teal, a pale mint at the top falling to `#00B392`, shaded in a deep teal. |
| C32 | **Aurora 3D on black** (`circle-aurora-3d-black`) | The ring itself in the aurora gradient, top left to bottom right, shaded in deep indigo. |
| C33 | **Sunset 3D on black** (`circle-sunset-3d-black`) | The ring in the sunset gradient, shaded in deep plum. |
| C34 | **White 3D on black** (`circle-white-3d-black`) | White, greying to `#C9CFCE` at the bottom, shaded in a dark grey. |

**Blueprint, for developer builds**

The ring on a blueprint, the way Apple marks its beta apps (Xcode-beta), so a developer build of Pico is told apart from the release at a glance in the Dock. A blue sheet with a fine grid (every 32px, stronger every 128px, so lines run through the centre) and the ring's construction drawn on it: dash-dot centre lines, the ring's middle circle dashed, and a dimension line under it with its diameter, `Ø 636`. Drawn by `blueprintFace()` and `lineDrawing()` in `build.mjs`.

| | Option | Idea |
|---|---|---|
| C35 | **Blueprint** (`circle-blueprint`) | The ring as a line drawing: its two edges drawn thick and its section hatched and lightly filled, as a section through a part is, so it still reads as a solid ring at Dock and menu-bar sizes. On blueprint blue, `#2A66B3` to `#143B73`. |
| C36 | **Blueprint, white 3D** (`circle-blueprint-white-3d`) | The white soft 3D ring (as C17–C20) on the blueprint, shaded in a deep navy. |
| C37 | **Blueprint, neon** (`circle-blueprint-neon`) | Today's flat teal ring and its glow on the blueprint: the release icon, on the drawing board. |
| C38 | **Teal blueprint** (`circle-blueprint-teal`) | C35 on a deep teal sheet, `#136470` to `#06323A`, with mint lines: pico's colours instead of Apple's blue. |

The line drawings (C35, C38) are the most like a real blueprint but the softest at 32 and 16px; the solid rings (C36, C37) hold up best in the menu bar.

**Experimental**

Twelve more styles for the circle, to try out rather than to ship as they are. Each was drawn and checked one at a time, at 240px and at Dock and menu-bar sizes. `conic()` in `build.mjs` draws an angular gradient, which SVG lacks, as one thin slice per degree (C41, C44).

*Materials*

| | Option | Idea |
|---|---|---|
| C39 | **Liquid Glass** (`circle-glass`) | The ring as a piece of glass over a coloured face, after the Liquid Glass icons of macOS and iOS 26. Through it the face is magnified and frosted, a little lighter and teal; light catches its outer edge at the top left and its inner edge at the bottom right. Made for real in Icon Composer, which also gives an icon its dark, clear and tinted looks; whichever icon is chosen will need those. |
| C40 | **Neon tube** (`circle-neon-tube`) | Today's glow made literal: a wide glass neon tube bent into the ring on a dark brick wall, teal with a hot, pale core, lighting the wall around it. Its two ends at the bottom are painted out in black where they turn back into the wall. |
| C41 | **Machined metal** (`circle-metal`) | A turned aluminium part on a dark anodised face, the finished part to the blueprint's drawing: light running round it as on turned metal (bright at the top right and bottom left), fine concentric grooves, lit chamfers on both edges. |
| C42 | **Clay** (`circle-clay`) | The ring modelled in plasticine, after Clay's logo: a thick slab with soft, pillowy edges, its depth showing below it, an outline a little uneven as if pressed by hand, and saturated matte teal on white. The rounding is SVG's own lighting on the shape's blurred outline, as a height map lit from the top left. |
| C43 | **Sticker** (`circle-sticker`) | A die-cut vinyl sticker on a laptop lid: flat teal with a thick white border, lifted on a soft shadow, the vinyl's gloss across its top left. It would double as merch. |

*Graphic*

| | Option | Idea |
|---|---|---|
| C44 | **Conic gradient** (`circle-conic`) | The colour runs round the ring: pico's teal at the top, through cyan and blue to violet at the bottom, and back up the other side, with a glow in the same colours. In the app it could turn slowly while work runs. |
| C45 | **Segmented arcs** (`circle-segments`) | The ring cut into ten segments like Pico's spinner: the head at the top right full teal, each one behind it fading. The icon and the mascot share one picture of "working". |
| C46 | **Halftone** (`circle-halftone`) | The ring and its glow in dots on a 38px grid: touching in the ring, so it reads solid with a beaded edge, and shrinking away from it for the glow. Pairs with Pico's pixel art. |
| C47 | **Paper layers** (`circle-paper`) | Three paper rings stacked on a paper card, deep teal to pico's teal, each narrower than the one under it with a soft shadow on it: picolayer, literally. |
| C48 | **Outline** (`circle-outline`) | The bold ring's two edges as thin teal lines, a double ring, with a faint glow: for the menu bar, favicons and docs. |
| C49 | **CRT phosphor** (`circle-crt`) | The ring glowing on a curved CRT screen in a dark bezel: scanlines, bloom, a slight red and blue fringe either side, a vignette and a glare. |
| C50 | **Eclipse** (`circle-eclipse`) | The ring as the corona of a total eclipse round a dark moon. As in a photograph of one, it is brightest in a thin band hugging the moon's edge and streams out unevenly beyond it: long soft plumes up and to the right and down and to the left, shorter ones to the sides. Drawn as a thin ray every 3 degrees, as long as the corona reaches at its angle, softened together, with finer streaks on top. White at the edge, turning to pico's teal. |

### The diamond

**Flat and 3D**

| | Option | Idea | Fed by |
|---|---|---|---|
| D1 | **Refined** (`refined`) | The picolayer mark: rounded tips, smoother curves, flat teal on near-black. | — |
| D2 | **3D refined** (`refined-3d`) | The refined mark, bigger and spaced out, lit like the 3D circle (C2). It fills 64% of the canvas instead of 57%, leaving about 18% clear on every side (inside Apple's icon safe area), and the petals sit further from the centre, so the gaps and the star between them are wider. Each petal is shaded as a raised piece, darker towards its edges, with a soft highlight on its upper-left slopes and a thin rim of light along its lower-right edge. | D1, C2 |
| D3 | **Tile** (`tile`) | The colours flipped: a solid teal tile with the mark cut out in near-black. It is easy to spot in a Dock, a tab bar or a list of avatars. | Perplexity's turquoise, ChatGPT's single-colour mark |

**Subtle 3D**

The refined mark with only a little depth, after the Rex Mac app icon (a pale mark with a soft gradient and a soft shadow on a gradient face) and the [Better Stack iPhone app](https://apps.apple.com/app/better-stack-on-call/id6739978181) icon (flat white shapes on a flat colour, a soft shadow down and to the right, a hint of a bevel). Each has a soft gradient on the mark, a gentle bevel (a faint light along the edges that face up, a faint shade along the edges that face down) and a soft shadow under it: no gloss, no specular streak. The mark fills 60% of the canvas. All of them are drawn by `raised()` in `build.mjs`.

| | Option | Idea |
|---|---|---|
| D4 | **Soft** (`soft`) | The least depth: teal fading slightly darker towards the bottom, a faint light along the upper edges, a short soft shadow, on the refined icon's near-black. |
| D5 | **Soft bevel** (`soft-bevel`) | The same with a slightly wider, stronger bevel and a faint teal light around the mark. |
| D6 | **White soft bevel** (`soft-bevel-white`) | D5's mark in white, cooling a little to a pale grey at the bottom, with a grey shade along its lower edges and a faint white light around it, on plain black (not the teal-tinted near-black). |

**Pixel**

The mark sampled onto a grid, offset half a cell so a column and a row run down the centre: the star's narrow rays then fall inside one cell each and stay open. The teal steps down row by row, after Mistral's pixel M and its gradient rows.

| | Option | Idea |
|---|---|---|
| D7 | **Pixel** (`pixel`) | The mark at 57% of the canvas on 32px cells. |
| D8 | **Pixel, large** (`pixel-large`) | D7 bigger: 68% of the canvas, on 36px cells, so it reads as the same design scaled up. |
| D9 | **Pixel, soft bevel** (`pixel-soft-bevel`) | D8 raised with the soft bevel: each cell keeps its row's colour, and each step of the staircase catches a tight light on top and a tight shade underneath. |
| D10 | **White pixel** (`pixel-white`) | D8 in white on plain black, stepping down row by row to a pale grey. |

## As a profile picture on X

`bun scripts/export.mjs ~/Downloads/picolayer-icons` writes every option as a PNG named by its number and what it is (`D5-soft-bevel-teal-mark-on-black.png`), in a folder per sheet (`circle/`, `diamond/`): 1024×1024 in the folder, 400×400 (X's profile picture size) in `400x400/`, and `x-preview.png`, every option on that sheet cropped to a circle on X's dark and light backgrounds, at 200, 48 and 32px. X crops avatars to the circle inside the square; every icon here is a full-bleed square with its mark well inside that circle (the biggest marks, D8–D10, reach about 70% of the canvas across, the rings about 64%, and the corners of the pixel circles' dim glow cells about 80%), so the files are the icons as they are, with nothing cut off.

## What other AI brands are doing

| Brand | What the mark is going for | Used in |
|---|---|---|
| **Claude** (Anthropic) | An uneven spark or asterisk, drawn as if by hand, in warm terracotta. Its trademark filing calls it a "creative spark". It deliberately looks nothing like the cold blue of tech. [DesignRush](https://www.designrush.com/best-designs/logo/claude-logo-design-the-ai-mark-built-to-look-none-of-its-rivals) · [1000logos](https://1000logos.net/claude-logo/) | — (the spark direction was dropped) |
| **Gemini** (Google) | A four-point "spark" with rounded points. In 2025 it moved to Google's four-colour gradient, so it reads as part of the Google family. [9to5Google](https://9to5google.com/2025/06/30/new-gemini-icon/) · [Creative Bloq](https://www.creativebloq.com/design/logos-icons/googles-new-gemini-logo-finally-feels-part-of-the-family) | — (the spark direction was dropped) |
| **OpenAI / ChatGPT** | The 2025 refresh kept the blossom but made its strokes even and its centre more open. It is single-colour and used sparingly. The wordmark, the OpenAI Sans typeface and a pulsing "voice" dot carry more of the identity. [Wallpaper](https://wallpaper.com/tech/openai-has-undergone-its-first-ever-rebrand-giving-fresh-life-to-chatgpt-interactions) · [Fast Company](https://www.fastcompany.com/91273217/open-ai-rebrand-chat-gpt-logo) | D3 · Tile (one colour, no effects) |
| **Perplexity** | Outlined rectangles that combine a cursor, an asterisk for citations and an open book, by Smith & Diction. It is shown mostly in turquoise on dark, or the reverse. [Smith & Diction](https://medium.com/smith-diction/branding-perplexity-ai-70eb2cb2ef48) · [brand hub](https://www.perplexity.ai/hub/brand) | D3 · Tile |
| **Cursor** | A cube with a cursor in it. The refresh, made with Chimera, kept it but softened the corners and opened a gap between the cursor and the walls. The mark comes as 2D by default and 2.5D for large uses. [Cursor brand](https://cursor.com/brand) · [Design Compass](https://designcompass.org/en/2025/11/27/typographically-focused-branding-of-ai-tool-cursors/) | D2 · 3D refined, C2 · 3D circle (depth for large uses) |
| **Raycast** | They tried glass cubes and magnifiers for a 3D icon, then settled on a keycap, for the keyboard. It is tactile and built from flat faces. [Raycast blog](https://raycast.com/blog/a-fresh-look-and-feel) | D2 · 3D refined, C2 · 3D circle, C4–C5 · dark 3D |
| **Mistral** | A pixel-built M with gradient rows from yellow to red, by Sylvain Boyer Studio. It suggests modular building and nods to 8-bit games. [Mistral brand](https://mistral.ai/brand) · [Logos-World](https://logos-world.net/mistral-ai-unveils-new-logo-and-brand-identity/) | C6–C11 · Pixel circles, D7–D10 · Pixel marks |
| **Linear** | A wordmark first. Its icon is a simple "chip" for small places, and app icon refreshes come with each UI reset. It shows restraint more than ornament. [Linear brand](https://linear.app/brand) · [Linear changelog](https://linear.app/changelog/2024-03-20-new-linear-ui) | D1 · Refined (restraint), D3 · Tile (the chip) |

What they share:

- Most of them are **one flat colour** and look good at 16px.
- Depth, where it exists, comes from **flat planes** (Cursor 2.5D, Raycast) rather than glossy effects. The 3D refined mark and the 3D circle go further than they do, towards Apple's own icons.
- The four-point **spark** has become the shorthand for "AI", which is why the spark direction was dropped: legible, but the least distinctive.

## Geometry

`scripts/geometry.mjs` rebuilds the diamond mark from parameters. It keeps the original's straight outer edges, proportions and gaps, rounds the sharp tips, and lets the inner curves flow into them. It also samples the petals as polygons for the pixel grid (`petalPolygons`). The circles are drawn in `build.mjs`: `torus()` draws every 3D ring (C2, C4–C5, C17–C34), `softTorus()` the soft ones (C17–C34), and `pixelCircle()` every pixel ring (C6–C11). The 3D refined mark uses the same geometry with the petals pushed out (`D` 340 instead of 317.45). `pixelMark()` in `build.mjs` samples the mark onto a grid at a given cell size and fill (D7 at 32px and 57%, D8–D10 at 36px and 68%). `svg/mark-refined.svg` and `svg/mark-refined-light.svg` are the mark alone, on a transparent background.

## Originals

| File | What it is |
|---|---|
| `originals/org-avatar-github.png` | The org avatar as GitHub serves it today (460×460): `#16C484` on black. |
| `originals/picolayer-mark.svg` | The same mark as a vector, from `picolayer/hardening-bot` → `static/logo.svg`. |
| `originals/pico-app-icon.svg` | Pico's Mac app icon as it ships, copied from `ui/src-tauri/icons/icon.svg`: the neon circle. |

## Rebuild

```sh
bun scripts/tokens-from-design-system.ts   # only when the design system changes → tokens.json
bun scripts/build.mjs                      # → svg/
bun scripts/render.mjs                     # → png/, circle.png and diamond.png (headless Chrome + sips)
bun scripts/export.mjs <folder>            # → <folder>/circle/ and <folder>/diamond/: *.png (1024), 400x400/, x-preview.png
```
