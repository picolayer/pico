// What profiles fill Pico with.

import { readFileSync } from 'node:fs'
import { join } from 'node:path'
import type { CardContent, Entity, FieldValue, Message } from '../src/shared/protocol'
import { claim, hear, putUp, setField } from '../e2e/app'

/** Things you'd tell Pico, for rows of what you've said. */
export const SAID = [
  'check the deploy',
  'fix the flaky test in the hub',
  'reply to Adil about the review',
  'is CI green?',
]

/** The examples `pico-hub demo` puts up: what they're about, the messages they came from (named by
 * a local id, which a card's `from` names), and the cards, with the fields their extensions set. */
interface Demo {
  entities: Entity[]
  heard: (Omit<Message, 'key'> & { id: string })[]
  cards: (CardContent & { from?: string[]; fields?: Record<string, FieldValue> })[]
}
const DEMO = JSON.parse(readFileSync(join(import.meta.dirname, '../../crates/hub/src/demo.json'), 'utf8')) as Demo

/** `count` cards as big as real ones, the examples over and over (each titled with its number), as
 * `pico-hub demo` puts them up: about the people and projects it names, from the messages it heard. */
export async function putUpDemo(dir: string, count: number): Promise<void> {
  for (const entity of DEMO.entities) await claim(dir, entity)
  const heard = new Map<string, string>()
  for (const { id, ...message } of DEMO.heard) heard.set(id, (await hear(dir, message)).key)
  for (let i = 0; i < count; i++) {
    const { from, fields, ...card } = DEMO.cards[i % DEMO.cards.length]
    const up = await putUp(dir, {
      ...card,
      title: `${card.title} (${i + 1})`,
      ...(from ? { from: from.map((id) => heard.get(id)!) } : {}),
    })
    for (const [name, value] of Object.entries(fields ?? {})) {
      const [extension, field] = name.split('/')
      await setField(dir, up.key, `extension:${extension}`, field, value)
    }
  }
}
