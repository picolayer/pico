// Tasks named in text ("t24", as agents sometimes write them): shown as a pill with what the task
// did and how it went, never as a bare id. Only tasks monism knows become pills, so "t3" the
// command stays text when there's no task 3.

import { getContext, setContext } from 'svelte'
import type { TaskLine } from './api/types/TaskLine'

export type Tasks = {
  task: (id: number) => TaskLine | undefined
  thread: (task: TaskLine) => TaskLine[]
}

const KEY = Symbol('tasks')

/** Let text below this component show the tasks it names as pills. */
export function provideTasks(tasks: Tasks): void {
  setContext(KEY, tasks)
}

export function tasksHere(): Tasks | undefined {
  return getContext<Tasks | undefined>(KEY)
}

/** `t24`, on its own (not inside a word, path or version). */
const REF = /(?<![\w./#@-])t(\d{1,6})(?![\w-]|\.\w|\/)/g

/** `text` split into plain runs and the tasks it names. */
export function taskParts(text: string, tasks: Tasks | undefined): ({ text: string } | { task: TaskLine })[] {
  if (!tasks) return [{ text }]
  const out: ({ text: string } | { task: TaskLine })[] = []
  let at = 0
  for (const m of text.matchAll(REF)) {
    const task = tasks.task(Number(m[1]))
    if (!task) continue
    const start = m.index ?? 0
    if (start > at) out.push({ text: text.slice(at, start) })
    out.push({ task })
    at = start + m[0].length
  }
  if (at < text.length) out.push({ text: text.slice(at) })
  return out
}
