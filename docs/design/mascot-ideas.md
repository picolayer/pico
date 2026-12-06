# Mascot ideas for pico

Twelve mascot ideas for pico (brand: picolayer), six of them sketched. They are rough and meant for picking a direction. Nothing here changes the app icon or the logo. The icon options are in `design/icon-explorations/`.

![All six sketches](mascots/png/0-overview.png)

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

## The six sketched ideas

### 1 · Pico, the ring with a face

![Pico](mascots/png/1-pico.png)

- **What it is:** the neon ring from today's app icon as a small round creature. The ring is its body and the dark hole is its face. Pixel art on a 24×24 grid.
- **Why it fits:** it is the move pogon made, the logo with a face, so the shipped icon doesn't have to change. It lives where the ring already is, by the prompt. The ring shows state:
  - an arc that spins while workers run
  - the picolayer star above it when something needs you
  - broken open at the top right, under a striped road barrier, when it's blocked; its eyes squeeze shut (> <) and its mouth wobbles
  - full and bright when done
  - dim when asleep
- **Personality:** small, eager and quiet. It speaks only when it has something for you.
- **Visual style:** the pixel grid of options f, g and o–r in the icon PR, with the teal stepping darker row by row and mint eyes.
- **Logo and app icon:** keep the ring as the icon, and Pico is the ring waking up in the app. Or Pico's face becomes the icon (see below). It also works in one colour in the menu bar, and its spinner pose fits the Dynamic Island's compact view (both below).

#### Pico in the menu bar

![Pico in the menu bar](mascots/png/8-pico-menu-bar.png)

- **One colour.** It is a template image: macOS uses only its alpha and paints it black on a light menu bar and white on a dark one. So every pose has to read by its shape alone:
  - working: the arc is faint (22% alpha)
  - needs you: a small star in the top-right corner, with a clear gap cut in the ring around it
  - blocked: the ring breaks open and the eyes squeeze shut (> <)
  - done: happy closed eyes (^ ^) and a wide smile
  - asleep: the whole icon at 40%
- **Two sizes.** Drawn pixel by pixel on its own 16×16 and 18×18 grids, not scaled down from the 24×24 sprite. The @2x files double every pixel, so it stays pixel art on Retina screens. 16 is closer to the size of the system's own icons (Wi-Fi, battery); 18 has room for 2-pixel eyes and reads better at a glance.
- **Files.** `mascots/menubar/pico-<pose>-<16|18>Template.png` and `…Template@2x.png`, one pair per pose. The `Template` suffix tells AppKit to treat them as template images.
- **In the app.** Today's menu-bar icon is a plain ring (`ui/src-tauri/icons/tray.png`, already set as a template with `icon_as_template(true)`). Swapping in Pico is a file change. Showing state means setting the tray icon whenever the brief changes, and stepping the working arc through its frames on a timer.

#### Pico in the Dynamic Island

![Pico in the Dynamic Island](mascots/png/9-pico-dynamic-island.png)

- **Compact view.** Pico at work is on the leading side, and the trailing side shows how many tasks are running. Pico is 24 pt here, one cell per point, so its pixels land on whole device pixels at @3x. The same spot shows the other states with their own count (2 waiting on you, 1 blocked, ✓ 4 done). When another app's Live Activity shares the island (the minimal view), Pico sits alone in the small circle.
- **It can't spin there.** iOS redraws a Live Activity only when its content changes (system timers and progress bars aside), so the arc can't loop. It moves one step with each update instead, and the eight frames make one turn. The real spinning is for the Mac. `mascots/svg/pico-working-animated.svg` shows it spinning in a browser.
- **Fits the pico island idea.** Pico takes the place of the teal point in the compact view of idea 1, "the pico island", in `docs/ideas/dynamic-island.md` (on the `docs/dynamic-island-ideas` branch).

### 2 · The petal crew, the picolayer mark with faces

![The petal crew](mascots/png/2-petal-crew.png)

- **What it is:** the picolayer mark's four petals are four workers. The four-point star in the gap between them is the lead. The petals fly out to work and fold back into the mark when they're done.
- **Why it fits:** it is pico's model drawn literally: one lead with workers around it, which the user sees as one calm shape. When the mark is folded up, everything is done and there is nothing to see.
- **Personality:** the lead is calm and composed. The petals are busy and a bit goofy.
- **Visual style:** flat vector, on the geometry of the refined mark (option b), with a mint star.
- **Logo and app icon:** the mark stays the icon, and the faces appear only in bigger places (onboarding, empty states, the website). The app could open by unfolding the petals.
- **Watch out:** the icon PR notes that the four-point spark has become shorthand for "AI", and a star with a face leans into that.

### 3 · Moon, a moon jellyfish

![Moon](mascots/png/3-moon.png)

- **What it is:** a moon jellyfish (*Aurelia*). Seen from above, its see-through bell is a ring with four horseshoe-shaped rings inside it: the neon ring and the four petals in one animal.
- **Why it fits:**
  - It joins both of pico's current marks.
  - It drifts calmly.
  - It is made of see-through layers.
  - It glows.
  - Its tentacles reach out (the workers) while the bell stays still.
- **Personality:** calm, unhurried, a little dreamy. It never panics.
- **Visual style:** see-through vector with a soft glow, close to the neon look the app already has.
- **Logo and app icon:** the bell seen from above (ring, petals, an optional face) makes a strong icon (see below). Of the twelve, this is the shape pico could most clearly own.
- **Watch out:**
  - Jellyfish sting.
  - It has the most detail, so at 16 px it comes down to a ring with a blob inside.

### 4 · Lume, a firefly

![Lume](mascots/png/4-lume.png)

- **What it is:** a firefly whose glowing tail is the neon ring.
- **Why it fits:** it is calm signal over noise made literal. It stays dark while workers run and lights up only when something needs you, so a notification is Lume glowing. The menu-bar dot could be its tail.
- **Personality:** gentle, patient, a night worker.
- **Visual style:** vector with a soft glow and a dotted flight trail.
- **Logo and app icon:** the glowing dot on its own is the icon and the notification badge. The whole firefly appears in the app and on the website.

### 5 · Cairn, stacked stones

![Cairn](mascots/png/5-cairn.png)

- **What it is:** a cairn, the pile of stones hikers stack to mark the way.
- **Why it fits:** every stone is a layer (picolayer). A cairn is balanced and calm, and it shows you the way without saying anything. The top stone leads, and the pebbles at its base help.
- **Personality:** steady, unflappable, with a dry sense of humour.
- **Visual style:** soft vector, on the teal ramp from deep at the bottom to bright at the top.
- **Logo and app icon:** three stacked rounded shapes make a simple mark that also reads as "layers", with the spark above it as the notification.
- **Watch out:** it can look like a wellness or meditation brand.

### 6 · Wink, an elf owl

![Wink](mascots/png/6-wink.png)

- **What it is:** an elf owl, the smallest owl in the world at about 13 cm. One eye is the neon ring and the other winks.
- **Why it fits:** it is small, it keeps watch while you're away (overnight runs), and it is the wise one who leads. The wink says "I've got it".
- **Personality:** wise, wry, low-key.
- **Visual style:** dark teal vector with one glowing eye.
- **Logo and app icon:** the ring eye is today's icon, and the owl grows around it.
- **Watch out:** owls are a common mascot, so this is the least distinctive of the six.

## Six more, not sketched

| Name | What it is | Why it fits pico | Personality | Visual style | Logo and app icon |
|---|---|---|---|---|---|
| **Post** | A homing pigeon carrying one card in a tube on its leg. | pico brings you cards, and a homing pigeon always flies back home. Pigeons' necks really are an iridescent green-teal. | Dutiful, a little pompous, always on time. | Chunky pixel art or flat vector. | A card with a wing as the icon; cards could arrive in the app with a small wing flap. |
| **Raft** | A sea otter floating on its back. Otters hold hands while they sleep so they don't drift apart (a "raft"), and keep a favourite stone in a pouch under the arm. | A team that holds together, calm floating, and it keeps your cards in its pouch until you want them. | Warm, playful, calm. | Rounded vector. | A weak tie-in: it would replace the mark, the biggest brand change of the twelve. |
| **Zip** | A hummingbird, the smallest bird. It hovers in place, visits hundreds of flowers a day, and many have teal-green throats. | Small, precise and fast, and its colour is already pico's teal. | Quick, exact, focused. | Geometric flat vector. | A hummingbird silhouette makes a strong mark. Its energy is busy, though, the opposite of calm. |
| **Blink** | The terminal's block cursor with two eyes. It blinks when it needs a decision. | pico looks like a dark, solid terminal, and the prompt is the heart of the panel. | Terse and direct, the lead's own voice. | Pixel art, monospace. | A teal block cursor works at 16 px and in the menu bar. It is generic for developer tools. |
| **Bit** | A tardigrade (water bear): half a millimetre long and able to survive boiling, freezing and space. | pico-sized, and resilient like the daemon that keeps going through restarts, sleep and dropped networks. Eight stubby legs are many hands. | Unbothered, chunky, cheerful. | Rounded vector or pixel art. | A weak tie-in. It works as a side character or a sticker. |
| **Hop** | A tiny bellhop whose round cap is the neon ring, carrying one card on a tray. | A concierge who knows everyone in the building (the workers) and brings exactly what you asked for to your door. | Polite, discreet, quietly capable. | Flat character illustration, best kept faceless or abstract. | The cap or the tray as a mark. A person-like character is the hardest to keep simple. |

## As app icons

The three ideas that grow out of today's marks, as icons: under the macOS and iOS squircle, at 240 px, at Dock size (64) and at menu-bar sizes (32, 16), on dark and on light.

![As app icons](mascots/png/7-as-app-icons.png)

## How to choose

Pick the icon first, and the mascot follows:

- **The icon stays the ring:** **Pico.** It is the pogon move, it needs no change to the brand, its poses match the brief's four sections one to one (needs you, in progress, done, blocked), and pixel art makes new poses cheap. It already works in the menu bar and the Dynamic Island.
- **The icon moves to the picolayer mark:** **the petal crew.** It tells the lead-and-workers story best.
- **One shape that is both:** **Moon.** It is the most ownable of the twelve and the best one to hand to an illustrator next.

The animals (Lume, Wink, Post, Raft, Zip, Bit) and the characters (Cairn, Blink, Hop) work better as side characters than as the logo.

## Files

- `mascots/svg/`: the SVG source of every sketch, of the three icons and of Pico's two extra sheets, plus `pico-working-animated.svg` (Pico spinning, for a browser).
- `mascots/png/`: every sketch at 1024×1024, the overview sheet, the app icon sheet, and Pico in the menu bar (`8-pico-menu-bar.png`) and in the Dynamic Island (`9-pico-dynamic-island.png`).
- `mascots/menubar/`: Pico's menu-bar template images, every pose at 16 and 18 pt, @1x and @2x.
- `mascots/reference/`: two crops of pogon's mascot, as references.
- `mascots/build.mjs`: draws all of them. Rebuild with `bun docs/design/mascots/build.mjs` (needs Google Chrome, which renders the PNGs headless).
