// Screenshots a page with headless Chrome, so the result matches what a browser shows.
import { writeFileSync, mkdirSync } from 'fs';
import { execFileSync } from 'child_process';
import { pathToFileURL } from 'url';
import { tmpdir } from 'os';
import { join } from 'path';

const CHROME = process.env.CHROME ?? '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome';
export const TMP = join(tmpdir(), 'picolayer-icons');
mkdirSync(TMP, { recursive: true });

export function shoot(html, out, w, h, transparent = false) {
  const page = join(TMP, 'page.html');
  writeFileSync(page, html);
  execFileSync(CHROME, [
    '--headless=new', '--disable-gpu', '--hide-scrollbars', '--force-device-scale-factor=1',
    '--virtual-time-budget=4000', `--window-size=${w},${h}`, `--screenshot=${out}`,
    ...(transparent ? ['--default-background-color=00000000'] : []),
    pathToFileURL(page).href,
  ], { stdio: 'ignore' });
}

// One SVG drawn at `px` square, as a page to shoot.
export const iconPage = (svgPath, px) => `<html><body style="margin:0;background:transparent"><img src="${pathToFileURL(svgPath).href}" width="${px}" height="${px}" style="display:block"></body></html>`;
