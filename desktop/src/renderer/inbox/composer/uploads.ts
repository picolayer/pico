// What's attached to the prompt, each going to the hub as soon as it's attached (so a send needn't
// wait for it, mostly): its name and a picture of it to show, then the file as the hub keeps it, or
// why it couldn't. A chip in the prompt (nodes.tsx) names one by its id; whoever shows one hears
// when it changes.

import { useSyncExternalStore } from 'react'
import type { PicoApi, Upload } from '../../../shared/api'
import type { Attachment, Problem } from '../../../shared/protocol'

export interface Attaching {
  id: string
  name: string
  type: string
  /** On this Mac (one picked, dropped, captured, or found with `@`). */
  path: string | null
  /** A picture of it: a pasted picture itself, or the Finder's (Quick Look), once made. */
  picture: string | null
  /** A long paste's text, to show in its popup. */
  text: string | null
  state: 'sending' | 'kept' | 'failed'
  /** As the hub keeps it, once it has. */
  file: Attachment | null
  error: Problem | null
}

const all = new Map<string, Attaching>()
const listeners = new Map<string, Set<() => void>>()
const done = new Map<string, Promise<Attaching>>()
let next = 1

function put(a: Attaching): void {
  all.set(a.id, a)
  for (const f of listeners.get(a.id) ?? []) f()
}

/** What a file's name says it is, for one known only by its path. */
const nameOf = (path: string) => path.split('/').pop() || path

/** Send `upload` to the hub to be attached: its id, at once. `text` is a long paste's. */
export function attach(api: PicoApi, upload: Upload, text: string | null = null): string {
  const id = `a${next++}`
  const path = 'path' in upload ? upload.path : null
  const name = path ? nameOf(path) : 'name' in upload ? upload.name : 'file'
  const type = 'type' in upload ? upload.type : ''
  const picture =
    !path && 'bytes' in upload && type.startsWith('image/')
      ? URL.createObjectURL(new Blob([upload.bytes as Uint8Array<ArrayBuffer>], { type }))
      : null
  put({ id, name, type, path, picture, text, state: 'sending', file: null, error: null })
  if (path) {
    void api.thumbnail(path, 160).then((p) => {
      const a = all.get(id)
      if (p && a) put({ ...a, picture: p })
    })
  }
  done.set(
    id,
    api.upload(upload).then((r) => {
      const a = all.get(id) as Attaching
      const settled: Attaching =
        'file' in r
          ? { ...a, state: 'kept', file: r.file, type: r.file.type }
          : { ...a, state: 'failed', error: r.error }
      put(settled)
      return settled
    }),
  )
  return id
}

/** Attachment `id` as it is now. */
export const attaching = (id: string): Attaching | undefined => all.get(id)

/** Attachment `id`, kept up to date. */
export function useAttaching(id: string): Attaching | undefined {
  return useSyncExternalStore(
    (f) => {
      const set = listeners.get(id) ?? new Set()
      set.add(f)
      listeners.set(id, set)
      return () => set.delete(f)
    },
    () => all.get(id),
  )
}

/** Attachments `ids` once the hub has each (or couldn't). */
export function settled(ids: string[]): Promise<Attaching[]> {
  return Promise.all(ids.flatMap((id) => done.get(id) ?? []))
}
