// An SVG drawn to a PNG in the page (the Dock's icon: WebKit draws it as Safari would, filters and
// all), for the desktop app to hand to macOS.

/** `svg` as a PNG, `px` square. */
export async function rasterize(svg: string, px: number): Promise<Uint8Array> {
  const img = new Image(px, px)
  img.src = `data:image/svg+xml;charset=utf-8,${encodeURIComponent(svg)}`
  await img.decode()
  const canvas = document.createElement('canvas')
  canvas.width = px
  canvas.height = px
  const ctx = canvas.getContext('2d')
  if (!ctx) throw new Error('no canvas')
  ctx.drawImage(img, 0, 0, px, px)
  const blob = await new Promise<Blob>((ok, fail) => canvas.toBlob((b) => (b ? ok(b) : fail(new Error('no PNG'))), 'image/png'))
  return new Uint8Array(await blob.arrayBuffer())
}

/** `svg` as an image's address, for an `<img>`. */
export const svgUrl = (svg: string) => `data:image/svg+xml;charset=utf-8,${encodeURIComponent(svg)}`
