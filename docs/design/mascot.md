# Pico, the mascot

pico's mascot is **Pico**: the neon ring from the app icon as a small creature, drawn as pixel art. Its poses match what the brief shows (needs you, in progress, blocked, done), and it works in one colour in the menu bar and in the iPhone's Dynamic Island. Nothing here changes the app icon or the logo yet. The icon options are in `design/icon-explorations/`.

Twelve ideas were sketched or listed before Pico was chosen. The others (the petal crew, Moon, Lume, Cairn, Wink and six more) were dropped.

![Pico](mascots/png/1-pico.png)

## What pogon does with its mascot

[pogon.build](https://pogon.build/) has a mascot called **Pogi**. Nothing on the page introduces it; the only mention is one line in the Slack section: "Ask in any thread. Pogi answers right there."

![Pogi peeking over the Slack window on pogon.build](mascots/reference/pogon-pogi-in-slack.png)

![Pogi's poses, from the site's markup](mascots/reference/pogon-pogi-poses.png)

**How it looks**

- A round blob drawn as pixel art on a 32×32 grid, with a single antenna, two square eyes, a small smile, stubby arms and feet.
- The right edge of its body breaks up into a dithered checkerboard. pogon's logo does the same thing: a circle split in two, with the right half dithered. **Pogi is the logo with a face.**
- One colour. The fills are CSS variables (`--pogi-body`, `--pogi-ink`, `--pogi-stalk`) that fall back to the theme's foreground and background, so it follows the theme. There is a pink variant with a bow, which is also the avatar of a Slack user in the mockup.
- Five poses in the markup:
  - neutral, smiling
  - surprised, with an "o" mouth
  - happy, with its eyes closed
  - sleepy, with signal dots coming off its antenna
  - asleep, with a "z", dithered all over as if it had faded out

**Where it shows up** (from the page markup)

- In the Slack section, peeking over the Slack window, as the bot's persona.
- In the navigation menu.
- At the final call to action ("Clear the queue… Keep the decisions.").
- Asleep in the footer.

It never takes over. The hero is the product screenshot, and the site is near-black with dotted and dithered fields and small pixel illustrations (a laptop, a cloud, a bell). Its pixel style matches everything else on the page.

**What works**

1. **The mascot is the logo with a face.** The logo stays simple and abstract, and the mascot adds personality without a second visual language.
2. **A tiny grid.** It reads as an avatar, an emoji or a favicon, and a new pose is a few pixels.
3. **Expressive with almost nothing.** Two square eyes and a mouth. The antenna shows state: dots while it's transmitting, a "z" while it's asleep.
4. **States, not decoration.** The poses match what the product is doing (working, done, asleep).
5. **One colour, from the theme.** It sits in the UI without fighting it.
6. **Used sparingly,** only where the product talks to you (the Slack bot, a call to action), never on every screen.
7. **The name is a pet form of the product's name** (Pogon → Pogi). pico's mascot simply carries the product's name: Pico.

## What a pico mascot should carry

- **Small.** "pico" means tiny.
- **Layers.** picolayer.
- **A lead with helpers.** One calm character the user talks to, with busy ones behind it.
- **Calm signal over noise.** Quiet while work runs; it lights up only when something needs you.
- **pico's look.** Teal `#00F0C8` on the teal-tinted near-black `#050C0A`, holding up at 16 px.
- **States that match the brief:** idle, working (In progress), needs you, blocked, done, asleep.

Where it could show up in pico:

- the empty brief ("nothing needs you")
- the menu-bar icon's state
- the iPhone's Dynamic Island and Live Activity
- notifications
- onboarding
- the website
- the Slack or GitHub bot's avatar

## Pico, the ring with a face

- **What it is:** the neon ring from today's app icon as a small round creature. The ring is its body and the dark hole is its face. Pixel art on a 24×24 grid.
- **Why it fits:** it is the move pogon made, the logo with a face, so the shipped icon doesn't have to change. It lives where the ring already is, by the prompt. The ring shows state:
  - an arc that spins while workers run
  - the picolayer star above it when something needs you
  - broken open at the top right, under a striped road barrier, when it's blocked; its eyes squeeze shut (> <) and its mouth wobbles
  - full and bright when done
  - dim when asleep
- **Personality:** small, eager and quiet. It speaks only when it has something for you.
- **Visual style:** the pixel grid of the pixel circles (C6–C11) and the pixel marks (D7–D10) in the icon explorations, with the teal stepping darker row by row and mint eyes.
- **Logo and app icon:** keep the ring as the icon, and Pico is the ring waking up in the app. Or Pico's face becomes the icon (see below). Pico is the ring, so it goes with the circle icons (C1–C23); if the icon moves to the diamond, Pico still works as the ring in the app. It also works in one colour in the menu bar, and its spinner pose fits the Dynamic Island's compact view (both below).

### Pico in the menu bar

![Pico in the menu bar](mascots/png/3-pico-menu-bar.png)

- **One colour.** It is a template image: macOS uses only its alpha and paints it black on a light menu bar and white on a dark one. So every pose has to read by its shape alone:
  - working: the arc is faint (22% alpha)
  - needs you: a small star in the top-right corner, with a clear gap cut in the ring around it
  - blocked: the ring breaks open and the eyes squeeze shut (> <)
  - done: happy closed eyes (^ ^) and a wide smile
  - asleep: the whole icon at 40%
- **Two sizes.** Drawn pixel by pixel on its own 16×16 and 18×18 grids, not scaled down from the 24×24 sprite. The @2x files double every pixel, so it stays pixel art on Retina screens. 16 is closer to the size of the system's own icons (Wi-Fi, battery); 18 has room for 2-pixel eyes and reads better at a glance.
- **Files.** `mascots/menubar/pico-<pose>-<16|18>Template.png` and `…Template@2x.png`, one pair per pose. The `Template` suffix tells AppKit to treat them as template images.
- **In the app.** Today's menu-bar icon is a plain ring (`ui/src-tauri/icons/tray.png`, already set as a template with `icon_as_template(true)`). Swapping in Pico is a file change. Showing state means setting the tray icon whenever the brief changes, and stepping the working arc through its frames on a timer.

### Pico in the Dynamic Island

![Pico in the Dynamic Island](mascots/png/4-pico-dynamic-island.png)

- **Compact view.** Pico at work is on the leading side, and the trailing side shows how many tasks are running. Pico is 24 pt here, one cell per point, so its pixels land on whole device pixels at @3x. The same spot shows the other states with their own count (2 waiting on you, 1 blocked, ✓ 4 done). When another app's Live Activity shares the island (the minimal view), Pico sits alone in the small circle.
- **It can't spin there.** iOS redraws a Live Activity only when its content changes (system timers and progress bars aside), so the arc can't loop. It moves one step with each update instead, and the eight frames make one turn. The real spinning is for the Mac. `mascots/svg/pico-working-animated.svg` shows it spinning in a browser.
- **Fits the pico island idea.** Pico takes the place of the teal point in the compact view of idea 1, "the pico island", in `docs/ideas/dynamic-island.md` (on the `docs/dynamic-island-ideas` branch).

## As an app icon

Pico's idle pose as an icon: under the macOS and iOS squircle, at 240 px, at Dock size (64) and at menu-bar sizes (32, 16), on dark and on light.

![Pico as an app icon](mascots/png/2-pico-as-an-app-icon.png)

## Files

- `mascots/svg/`: the SVG source of Pico's sheet of poses (`1-pico.svg`), its app icon (`icon-pico.svg`), its menu-bar and Dynamic Island sheets, and `pico-working-animated.svg` (Pico spinning, for a browser).
- `mascots/png/`: those sheets at 1024×1024: the poses, Pico as an app icon, Pico in the menu bar and in the Dynamic Island.
- `mascots/menubar/`: Pico's menu-bar template images, every pose at 16 and 18 pt, @1x and @2x.
- `mascots/reference/`: two crops of pogon's mascot, as references.
- `mascots/build.mjs`: draws all of them. Rebuild with `bun docs/design/mascots/build.mjs` (needs Google Chrome, which renders the PNGs headless).
