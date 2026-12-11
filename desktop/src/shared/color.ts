// Colour, measured as eyes see it: WCAG's contrast between two colours, OKLCH (lightness, chroma,
// hue, evenly spaced as eyes judge them) to change one while keeping its character, and how a
// colour looks with each kind of colour blindness.

type Rgb = [number, number, number]

const parse = (hex: string): Rgb => {
  const n = parseInt(hex.slice(1, 7), 16)
  return [(n >> 16) & 255, (n >> 8) & 255, n & 255].map((c) => c / 255) as Rgb
}

const format = (rgb: Rgb): string =>
  `#${rgb
    .map((c) =>
      Math.round(Math.min(1, Math.max(0, c)) * 255)
        .toString(16)
        .padStart(2, '0'),
    )
    .join('')}`

const toLinear = (c: number) => (c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4)
const fromLinear = (c: number) => (c <= 0.0031308 ? c * 12.92 : 1.055 * c ** (1 / 2.4) - 0.055)

/** WCAG's relative luminance of `hex` (#rrggbb; an alpha after it is left out). */
export function luminance(hex: string): number {
  const [r, g, b] = parse(hex).map(toLinear)
  return 0.2126 * r + 0.7152 * g + 0.0722 * b
}

/** WCAG's contrast ratio between two colours, 1 to 21. */
export function contrast(a: string, b: string): number {
  const [hi, lo] = [luminance(a), luminance(b)].sort((x, y) => y - x)
  return (hi + 0.05) / (lo + 0.05)
}

interface Lab {
  l: number
  a: number
  b: number
}

function oklab(rgb: Rgb): Lab {
  const [r, g, b] = rgb.map(toLinear)
  const l = Math.cbrt(0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b)
  const m = Math.cbrt(0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b)
  const s = Math.cbrt(0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b)
  return {
    l: 0.2104542553 * l + 0.793617785 * m - 0.0040720468 * s,
    a: 1.9779984951 * l - 2.428592205 * m + 0.4505937099 * s,
    b: 0.0259040371 * l + 0.7827717662 * m - 0.808675766 * s,
  }
}

/** sRGB (gamma-encoded, perhaps outside 0–1) from OKLab. */
function fromOklab({ l: L, a, b }: Lab): Rgb {
  const l = (L + 0.3963377774 * a + 0.2158037573 * b) ** 3
  const m = (L - 0.1055613458 * a - 0.0638541728 * b) ** 3
  const s = (L - 0.0894841775 * a - 1.291485548 * b) ** 3
  return [
    4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s,
    -1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s,
    -0.0041960863 * l - 0.7034186147 * m + 1.707614701 * s,
  ].map(fromLinear) as Rgb
}

export interface Lch {
  /** Lightness, 0 (black) to 1 (white). */
  l: number
  /** Chroma: 0 is grey; the most vivid colours are around 0.3. */
  c: number
  /** Hue, in degrees. */
  h: number
}

export function oklch(hex: string): Lch {
  const { l, a, b } = oklab(parse(hex))
  return { l, c: Math.hypot(a, b), h: ((Math.atan2(b, a) * 180) / Math.PI + 360) % 360 }
}

const inGamut = (rgb: Rgb) => rgb.every((c) => c >= -1e-4 && c <= 1 + 1e-4)

/** The colour at `lch`, its chroma lowered as far as it must be to show on a screen. */
export function fromOklch({ l, c, h }: Lch): string {
  const rad = (h * Math.PI) / 180
  const at = (chroma: number) => fromOklab({ l, a: chroma * Math.cos(rad), b: chroma * Math.sin(rad) })
  if (inGamut(at(c))) return format(at(c))
  let [lo, hi] = [0, c]
  for (let i = 0; i < 20; i++) {
    const mid = (lo + hi) / 2
    if (inGamut(at(mid))) lo = mid
    else hi = mid
  }
  return format(at(lo))
}

/** How far apart two colours look: OKLab's distance (about 0.02 is just noticeable). */
export function distance(x: string, y: string): number {
  const p = oklab(parse(x))
  const q = oklab(parse(y))
  return Math.hypot(p.l - q.l, p.a - q.a, p.b - q.b)
}

/** The kinds of colour blindness Pico draws for: red–green (protanopia, deuteranopia) and
 * blue–yellow (tritanopia). */
export type Deficiency = 'protanopia' | 'deuteranopia' | 'tritanopia'

/** Machado, Oliveira and Fernandes (2009): each, at full strength, on linear RGB. */
const SIMULATE: Record<Deficiency, number[][]> = {
  protanopia: [
    [0.152286, 1.052583, -0.204868],
    [0.114503, 0.786281, 0.099216],
    [-0.003882, -0.048116, 1.051998],
  ],
  deuteranopia: [
    [0.367322, 0.860646, -0.227968],
    [0.280085, 0.672501, 0.047413],
    [-0.01182, 0.04294, 0.968881],
  ],
  tritanopia: [
    [1.255528, -0.076749, -0.178779],
    [-0.078411, 0.930809, 0.147602],
    [0.004733, 0.691367, 0.3039],
  ],
}

/** `hex` as someone with `kind` sees it. */
export function simulate(hex: string, kind: Deficiency): string {
  const rgb = parse(hex).map(toLinear)
  const m = SIMULATE[kind]
  return format(
    m.map((row) => fromLinear(Math.min(1, Math.max(0, row[0] * rgb[0] + row[1] * rgb[1] + row[2] * rgb[2])))) as Rgb,
  )
}
