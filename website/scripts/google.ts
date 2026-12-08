// A stand-in for Google, enough to run the waitlist's Code.gs on this machine: a Sheet (in memory,
// or kept in a JSON file), the script lock, the outputs, and the web app's address answering the way
// Google's does. `bun run dev`, the tests and the end-to-end tests all run the real Code.gs on it.
import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs'
import { dirname } from 'node:path'

/** A cell Sheets would run as a formula. The real Code.gs never writes one; the tests check. */
export interface Formula {
  formula: string
}

/** A Sheet's rows, in memory or in a JSON file (an array of rows), with what Code.gs calls. */
export class FakeSheet {
  #rows: unknown[][] = []
  /** Set to make every write fail, as a full or deleted Sheet would. */
  failing = false

  constructor(readonly file?: string) {}

  rows(): unknown[][] {
    if (!this.file) return this.#rows
    return existsSync(this.file) ? JSON.parse(readFileSync(this.file, 'utf8')) : []
  }

  getLastRow() {
    return this.rows().length
  }

  getRange(row: number, column: number, rows: number, columns: number) {
    return { getValues: () => this.rows().slice(row - 1, row - 1 + rows).map((r) => r.slice(column - 1, column - 1 + columns)) }
  }

  appendRow(values: unknown[]) {
    if (this.failing) throw new Error('Service Spreadsheets failed while accessing document')
    // As Sheets does: a leading ' keeps a value as text and isn't kept; = + - or @ starts a formula.
    const row = values.map((v): unknown => {
      if (v instanceof Date) return v.toISOString()
      if (typeof v !== 'string') return v
      if (v.startsWith("'")) return v.slice(1)
      return /^[=+\-@]/.test(v) ? ({ formula: v } satisfies Formula) : v
    })
    const rows = [...this.rows(), row]
    if (!this.file) this.#rows = rows
    else {
      mkdirSync(dirname(this.file), { recursive: true })
      writeFileSync(this.file, JSON.stringify(rows))
    }
    return this
  }
}

/** What doPost and doGet hand back: TextOutput or HtmlOutput. */
export interface Output {
  content: string
  mime: string
  title?: string
}

export interface Google {
  sheet: FakeSheet
  /** Set when another signup holds the lock for longer than Code.gs waits. */
  locked: boolean
  /** Where Code.gs's logs go (on Google, the Executions log). */
  log(message: string): void
}

export interface Script {
  doPost(e: { parameter: Record<string, string>; postData: { contents: string; length: number; type: string } }): Output
  doGet(e?: unknown): Output
}

/** Runs Code.gs against the stand-in, the way Apps Script runs a project's files: one global scope. */
export function runAppsScript(code: string, google: Google): Script {
  const output = (content: string, mime: string) => {
    const out: Output & { setMimeType(m: string): unknown; setTitle(t: string): unknown } = {
      content,
      mime,
      setMimeType(m) {
        out.mime = m
        return out
      },
      setTitle(t) {
        out.title = t
        return out
      },
    }
    return out
  }
  const SpreadsheetApp = {
    getActiveSpreadsheet: () => ({
      getSheetByName: (name: string) => (name === 'Waitlist' ? google.sheet : null),
      insertSheet: () => google.sheet,
    }),
  }
  const LockService = { getScriptLock: () => ({ tryLock: () => !google.locked, releaseLock() {} }) }
  const ContentService = { createTextOutput: (text: string) => output(text, 'text/plain'), MimeType: { JSON: 'application/json', TEXT: 'text/plain' } }
  const HtmlService = { createHtmlOutput: (html: string) => output(html, 'text/html') }
  const console = { error: google.log, log: google.log }
  const run = new Function('SpreadsheetApp', 'LockService', 'ContentService', 'HtmlService', 'console', `${code}\nreturn { doPost, doGet }`)
  return run(SpreadsheetApp, LockService, ContentService, HtmlService, console) as Script
}

/**
 * The web app's address, answering as Google's does. A POST runs doPost. Google serves JSON and text
 * from another address: it answers 302 to a one-time URL there, which the browser follows with a GET.
 * Both answers let any site read them (`Access-Control-Allow-Origin: *`). A page (HtmlOutput) comes
 * back directly. `exec` is the web app's path; the one-time URLs go beside it, at `<exec>/echo`.
 */
export function webApp(script: Script, exec: string): (req: Request) => Promise<Response> {
  const pending = new Map<string, Output>()
  const cors = { 'access-control-allow-origin': '*' }
  const answer = (req: Request, out: Output): Response => {
    if (out.mime === 'text/html') return new Response(out.content, { headers: { 'content-type': 'text/html; charset=utf-8' } })
    const key = crypto.randomUUID()
    pending.set(key, out)
    return new Response(null, { status: 302, headers: { ...cors, location: new URL(`${exec}/echo?user_content_key=${key}`, req.url).toString() } })
  }
  return async (req) => {
    const url = new URL(req.url)
    if (url.pathname === `${exec}/echo`) {
      const out = pending.get(url.searchParams.get('user_content_key') ?? '')
      pending.delete(url.searchParams.get('user_content_key') ?? '')
      if (!out || req.method !== 'GET') return new Response('Not found', { status: 404, headers: cors })
      return new Response(out.content, { headers: { ...cors, 'content-type': `${out.mime}; charset=utf-8` } })
    }
    if (url.pathname !== exec) return new Response('Not found', { status: 404 })
    if (req.method === 'GET') return answer(req, script.doGet({ parameter: Object.fromEntries(url.searchParams) }))
    if (req.method !== 'POST') return new Response('Method not allowed', { status: 405 })
    const contents = await req.text()
    const type = req.headers.get('content-type') ?? ''
    // Google reads a urlencoded body into e.parameter, beside the query string's fields.
    const parameter = Object.fromEntries([...url.searchParams, ...(type.includes('application/x-www-form-urlencoded') ? new URLSearchParams(contents) : [])])
    return answer(req, script.doPost({ parameter, postData: { contents, length: Buffer.byteLength(contents), type } }))
  }
}
