// Bundles the waitlist's Apps Script (apps-script/waitlist.ts, with src/signup.ts) into one file,
// apps-script/Code.gs: the file pasted into the Sheet's Apps Script editor.
//
//   bun run apps-script            write apps-script/Code.gs
//   bun run apps-script --check    fail when the committed Code.gs is out of date (CI)
import { readFileSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'

const SITE = join(import.meta.dir, '..')
export const CODE_GS = join(SITE, 'apps-script/Code.gs')

const HEADER = `// Pico's waitlist: saves each signup as a row in this Sheet's "Waitlist" tab.
// Generated from website/apps-script/waitlist.ts by \`bun run apps-script\`. Change that file, not
// this one. How to set it up: website/README.md, "To go live".

/** Asks Google for this one Sheet only, not all of the account's Sheets. @OnlyCurrentDoc */
`

export async function buildAppsScript(): Promise<string> {
  const out = await Bun.build({ entrypoints: [join(SITE, 'apps-script/waitlist.ts')], format: 'esm', target: 'browser', minify: false })
  if (!out.success) throw new AggregateError(out.logs, 'the Apps Script did not build')
  // Apps Script has no modules: its files share one global scope, and Google calls doPost and doGet
  // by name. Bun keeps the exported functions as top-level declarations; the export list goes.
  const code = (await out.outputs[0]!.text()).replace(/\nexport \{[^}]*\};?\s*$/, '\n')
  for (const name of ['doPost', 'doGet']) if (!new RegExp(`^function ${name}\\(`, 'm').test(code)) throw new Error(`Code.gs has no top-level ${name}()`)
  if (/^\s*(import|export)\b/m.test(code)) throw new Error('Code.gs still has an import or export, which Apps Script cannot run')
  return HEADER + code
}

if (import.meta.main) {
  const code = await buildAppsScript()
  if (process.argv.includes('--check')) {
    if (readFileSync(CODE_GS, 'utf8') !== code) {
      console.error('apps-script/Code.gs is out of date: run `bun run apps-script` and commit it')
      process.exit(1)
    }
    console.log('apps-script/Code.gs is up to date')
  } else {
    writeFileSync(CODE_GS, code)
    console.log(`apps-script/Code.gs: ${(code.length / 1024).toFixed(1)} KB`)
  }
}
