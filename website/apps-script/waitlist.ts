// The waitlist's backend: a Google Apps Script web app that saves each signup as a row in a Google
// Sheet. GitHub Pages only serves files, so the form posts here instead.
//
// `bun run apps-script` bundles this file and src/signup.ts into apps-script/Code.gs, the one file
// pasted into the Sheet's Apps Script editor (website/README.md, "To go live"). On this machine,
// scripts/google.ts runs that same Code.gs against a stand-in for Google, for `bun run dev`, the
// tests and the end-to-end tests.
//
// Google answers every web app request with 200, so how it went is in the body. The page's script
// asks for JSON (`reply=json`) and gets `{ ok: true }` or `{ ok: false, error, message }`. A plain
// form post, without JavaScript, gets a short page instead. A new email and one already on the list
// get the same answer, so the form can't be used to find out who signed up.

import { MAX_BODY, MESSAGES, parseSignup, ROLES, type Fields, type Problem, type Signup } from '../src/signup'

/** The tab signups go to, and its header row. */
export const SHEET = 'Waitlist'
export const HEADER = ['Joined', 'Email', 'Name', 'Role', 'Source']

/** The part of a Google Sheet the waitlist uses. */
export interface Sheet {
  getLastRow(): number
  getRange(row: number, column: number, rows: number, columns: number): { getValues(): unknown[][] }
  appendRow(row: unknown[]): unknown
}

// The Google services this uses, as far as it uses them.
interface Output {
  setMimeType(type: unknown): Output
  setTitle(title: string): Output
}
declare const SpreadsheetApp: {
  getActiveSpreadsheet(): { getSheetByName(name: string): Sheet | null; insertSheet(name: string): Sheet } | null
}
declare const LockService: { getScriptLock(): { tryLock(ms: number): boolean; releaseLock(): void } }
declare const ContentService: { createTextOutput(text: string): Output; MimeType: { JSON: unknown; TEXT: unknown } }
declare const HtmlService: { createHtmlOutput(html: string): Output }

/** What Google passes doPost: the form's fields, parsed, and the body. */
interface PostEvent {
  parameter?: Fields
  postData?: { length?: number }
}

/** A signup, from the page's script (JSON back) or a plain form post (a page back). */
export function doPost(e: PostEvent): Output {
  const fields = e?.parameter ?? {}
  const problem = signUp(fields, e?.postData?.length ?? 0, new Date())
  return fields.reply === 'json' ? json(problem) : page(problem)
}

/** Opening the web app's address: says it's running, so the deployment is easy to check. */
export function doGet(): Output {
  return ContentService.createTextOutput("Pico's waitlist is running. Sign up on the Pico website.").setMimeType(ContentService.MimeType.TEXT)
}

/** Checks the fields and saves the signup. Returns what went wrong, or null. */
export function signUp(fields: Fields, length: number, now: Date): Problem | null {
  if (length > MAX_BODY) return 'too_large'
  const signup = parseSignup(fields, now)
  if (signup === 'bot') return null
  if (typeof signup === 'string') return signup
  // One signup at a time, so two posts of one email can't both be added.
  const lock = LockService.getScriptLock()
  if (!lock.tryLock(10000)) return 'busy'
  try {
    add(sheet(), signup)
    return null
  } catch (err) {
    // The Executions log in the Apps Script editor. Never the email.
    console.error(`waitlist: the sheet failed: ${err instanceof Error ? err.message : String(err)}`)
    return 'store_failed'
  } finally {
    lock.releaseLock()
  }
}

function sheet(): Sheet {
  const book = SpreadsheetApp.getActiveSpreadsheet()
  if (!book) throw new Error('the script is not part of a Sheet: create it from the Sheet, with Extensions, then Apps Script')
  return book.getSheetByName(SHEET) ?? book.insertSheet(SHEET)
}

/** Adds the signup unless its email is already on the list. The first signup for an email is kept. */
export function add(sheet: Sheet, signup: Signup): 'added' | 'exists' {
  const last = sheet.getLastRow()
  if (last === 0) sheet.appendRow(HEADER)
  const emails = last > 1 ? sheet.getRange(2, 2, last - 1, 1).getValues().map(([email]) => String(email).toLowerCase()) : []
  if (emails.includes(signup.email)) return 'exists'
  sheet.appendRow(row(signup))
  return 'added'
}

/** A signup as a row: when, email, name, role, source. */
export function row(signup: Signup): unknown[] {
  return [new Date(signup.at), text(signup.email), text(signup.name ?? ''), signup.role ? ROLES[signup.role] : '', text(signup.source ?? '')]
}

/** Sheets runs a cell that starts with = + - or @ as a formula. A leading ' keeps it text, and doesn't show. */
export const text = (value: string) => (/^[=+\-@]/.test(value) ? `'${value}` : value)

function json(problem: Problem | null): Output {
  const body = problem ? { ok: false, error: problem, message: MESSAGES[problem] } : { ok: true }
  return ContentService.createTextOutput(JSON.stringify(body)).setMimeType(ContentService.MimeType.JSON)
}

/** The page a form post without JavaScript lands on. Google shows it on its own address, so it says how to get back. */
export function page(problem: Problem | null): Output {
  const [title, text] = problem
    ? ["That didn't go through.", `${MESSAGES[problem]} Go back to the Pico site to try again.`]
    : ["You're on the list.", "We'll email you when there's a place for you. Go back to return to the Pico site."]
  const html = `<!doctype html><meta name="viewport" content="width=device-width, initial-scale=1"><style>
body{margin:0;min-height:100vh;display:grid;place-items:center;background:#000;color:#f4f4f6;font:16px/1.5 -apple-system,BlinkMacSystemFont,"Segoe UI",sans-serif}
main{max-width:28rem;padding:2rem;text-align:center}h1{margin:0 0 .25rem;font-size:1.375rem;font-weight:650}p{margin:0;color:#9b9ca6}
</style><main><h1>${title}</h1><p>${text}</p></main>`
  return HtmlService.createHtmlOutput(html).setTitle('Pico waitlist')
}
