# picolayer icon explorations

These are modernised takes on the picolayer mark: four petals on the sides of a diamond, with a four-point star in the space between them. Nothing here replaces a live icon yet. The GitHub org avatar and the app icons are unchanged.

![comparison](comparison.png)

## Originals

| File | What it is |
|---|---|
| `originals/org-avatar-github.png` | The org avatar as GitHub serves it today (460×460): `#16C484` on black. |
| `originals/picolayer-mark.svg` | The same mark as a vector, from `picolayer/hardening-bot` → `static/logo.svg`. |

The Pico app icon (`ui/src-tauri/icons/icon.svg`, a neon ring on black) and the iPhone icon are a different mark, so they were left out of this exploration. `picolayer/pico-docs` uses a plain "P" as its logo.

## Colours, type and style

These come from the design system builder (`~/Developer/design-systems`). `scripts/tokens-from-design-system.ts` runs its own token code with the brand colour `#16C484` and saves the result to `tokens.json`:

- **Brand ramp.** `#16C484` stays exactly as it is and becomes step 400. The variants use steps 50–950 around it for light, shade and rims.
- **Neutrals.** Brand-tinted greys. Step 950 `#060C08` replaces pure black.
- **Shadows.** The system's *soft* elevation (`lg`, plus `md` for glass), scaled ×1.6 for a 1024px icon.
- **Type.** The comparison sheet uses Inter at weight 600 with −0.02em tracking, and JetBrains Mono for the labels.

No saved picolayer system was found in the builder. Its base settings were used, with the picolayer green and brand-tinted neutrals. If you export your `design-system.json`, the tokens can be rebuilt from it exactly.

## Geometry

`scripts/geometry.mjs` rebuilds the mark from parameters. The straight outer edges, the proportions and the gaps match the original. Two things change:

- The chamfered, sharp tips become soft rounded tips.
- The inner curves now flow smoothly into those tips.

`svg/mark-refined.svg` is that mark alone, on a transparent background.

## Variants

All variants are 1024×1024 full-bleed squares, so they work as the GitHub avatar and under any rounded mask. Each has an SVG source in `svg/` and PNGs in `png/` at 1024 and 512.

| | Variant | Idea |
|---|---|---|
| a | **Refined** (`a-refined`) | Flat, as today, with the refined geometry on brand-tinted near-black. This is the safest step, because nobody would read it as a new logo. |
| b | **Soft depth** (`b-soft-depth`) | Each petal is lit from above (brand 300 → 400 → 600). A thin bevel highlight runs along the top, a shade along the bottom, and the system's soft shadow sits underneath, on a gently lit charcoal. It looks subtly 3D and holds up well at small sizes. |
| c | **Frosted glass** (`c-frosted-glass`) | Brand light glows under each petal. The petals are frosted, brand-tinted panes with a bright rim and a soft sheen. The middle is kept dark, so the four-point star stays crisp. This is the most premium of the four, but it loses the most detail at 20px. |
| d | **Porcelain** (`d-porcelain`) | The light twin of *soft depth*: brand-tinted off-white, green petals and a green-tinted soft shadow. It is for light pages, docs and social cards. |

The bottom rows of the comparison show each icon at 64, 32 and 20px on GitHub's dark and light backgrounds. That is where an avatar mostly lives.

## Rebuild

```sh
bun scripts/tokens-from-design-system.ts   # only when the design system changes → tokens.json
bun scripts/build.mjs                      # → svg/
bun scripts/render.mjs                     # → png/ and comparison.png (headless Chrome)
```
