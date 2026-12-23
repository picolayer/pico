import { createHash } from 'node:crypto'
import { mkdtempSync, rmSync, writeFileSync } from 'node:fs'
import { type IncomingMessage, type Server, createServer } from 'node:http'
import type { AddressInfo } from 'node:net'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { afterEach, beforeEach, describe, expect, it } from 'vitest'
import { HubClient, HubError } from '../src/main/hub'

/** What the fake hub was sent. */
interface Heard {
  method: string
  url: string
  type: string | undefined
  body: Buffer
}

let server: Server
let heard: Heard[]
let kept: Map<string, Buffer>
let client: HubClient
let dir: string

const read = async (req: IncomingMessage) => {
  const chunks: Buffer[] = []
  for await (const c of req) chunks.push(c as Buffer)
  return Buffer.concat(chunks)
}

// A hub that keeps files by their hash and says back what it's told, as the real one does.
beforeEach(async () => {
  heard = []
  kept = new Map()
  dir = mkdtempSync(join(tmpdir(), 'pico-hub-test-'))
  server = createServer((req, res) => {
    void (async () => {
      const body = await read(req)
      heard.push({ method: req.method ?? '', url: req.url ?? '', type: req.headers['content-type'], body })
      const url = new URL(req.url ?? '', 'http://hub')
      res.setHeader('content-type', 'application/json')
      if (req.method === 'PUT' && url.pathname === '/v1/files') {
        const hash = createHash('sha256').update(body).digest('hex')
        kept.set(hash, body)
        res.end(
          JSON.stringify({
            hash,
            name: url.searchParams.get('name'),
            bytes: body.length,
            type: req.headers['content-type'],
          }),
        )
      } else if (req.method === 'GET' && url.pathname.startsWith('/v1/files/')) {
        const file = kept.get(url.pathname.slice('/v1/files/'.length))
        if (!file) {
          res.statusCode = 404
          res.end(JSON.stringify({ code: 'not_found', message: 'no such file' }))
        } else {
          res.setHeader('content-type', 'application/octet-stream')
          res.end(file)
        }
      } else if (url.pathname === '/v1/stream') {
        res.setHeader('content-type', 'text/event-stream')
        res.end('data: {not json\n\n')
      } else if (req.method === 'POST' && url.pathname === '/v1/say') {
        const said = JSON.parse(body.toString()) as object
        res.end(JSON.stringify({ key: 'm1', seq: 1, at: 0, ...said }))
      } else {
        res.statusCode = 404
        res.end(JSON.stringify({ code: 'not_found', message: 'no such route' }))
      }
    })()
  })
  await new Promise<void>((r) => server.listen(0, '127.0.0.1', r))
  client = new HubClient(`http://127.0.0.1:${(server.address() as AddressInfo).port}`, 'token')
})

afterEach(async () => {
  await new Promise((r) => server.close(r))
  rmSync(dir, { recursive: true, force: true })
})

describe('files said to the hub', () => {
  it('uploads a file streamed from disk, named and typed by its name, and fetches it back whole', async () => {
    const path = join(dir, 'Shot.PNG')
    const bytes = Buffer.alloc(300_000, 7)
    writeFileSync(path, bytes)
    const shot = await client.upload(path)
    expect(shot).toMatchObject({ name: 'Shot.PNG', bytes: bytes.length, type: 'image/png' })
    expect(heard[0]).toMatchObject({ method: 'PUT', url: '/v1/files?name=Shot.PNG', type: 'image/png' })
    expect((await client.file(shot.hash)).equals(bytes)).toBe(true)
    expect((await client.upload(path, 'image/x-custom')).type).toBe('image/x-custom')
  })

  it('uploads bytes as a file, its name escaped in the query', async () => {
    const a = await client.uploadBytes('notes & more.txt', 'text/plain', new TextEncoder().encode('long paste'))
    expect(a).toMatchObject({ name: 'notes & more.txt', bytes: 10, type: 'text/plain' })
    expect(heard[0].url).toBe('/v1/files?name=notes%20%26%20more.txt')
  })

  it('says files, mentions and time spent writing only when there are some, so plain text is sent as before', async () => {
    await client.say('fix it')
    expect(JSON.parse(heard[0].body.toString())).toEqual({ text: 'fix it' })
    const shot = await client.uploadBytes('a.png', 'image/png', new Uint8Array([1, 2, 3]))
    const r = await client.say('', [shot], ['person:ana'])
    expect(JSON.parse(heard[2].body.toString())).toEqual({ text: '', files: [shot], about: ['person:ana'] })
    expect(r.files).toEqual([shot])
    expect(r.about).toEqual(['person:ana'])
    // How long you wrote it, if you did (what's said again wasn't written again).
    await client.say('and this', [], [], 4200)
    expect(JSON.parse(heard[3].body.toString())).toEqual({ text: 'and this', wrote_ms: 4200 })
  })

  it("won't ask for a file by anything but its hash", async () => {
    await expect(client.file('../hub.db')).rejects.toBeInstanceOf(HubError)
    expect(heard).toEqual([])
    // Said as a file the hub doesn't have, not as a card gone.
    await expect(client.file('0'.repeat(64))).rejects.toMatchObject({ problem: { code: 'no_file' } })
    await expect(client.fullText('0'.repeat(64))).rejects.toMatchObject({ problem: { code: 'no_text' } })
  })
})

describe("the hub's stream", () => {
  it("an event that isn't JSON is a problem in the hub, not the hub out of reach", async () => {
    const events = client.stream(0, new AbortController().signal)
    await expect(events.next()).rejects.toMatchObject({ problem: { code: 'internal' } })
  })
})
