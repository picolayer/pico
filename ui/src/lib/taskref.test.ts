import { expect, test } from 'vitest'
import type { TaskLine } from './api/types/TaskLine'
import { taskParts } from './taskref'

const t24 = { task_id: 24, situation_id: 3, title: 'Diagnose slow internet on OpenVPN', status: 'done' } as TaskLine
const tasks = { task: (id: number) => (id === 24 ? t24 : undefined), thread: () => [t24] }

test('a task named in text is a pill; ids monism doesn’t know, and look-alikes, stay text', () => {
  expect(taskParts('Before t24, the VPN sent all DNS to 10.0.0.2. t24 then left a command.', tasks)).toEqual([
    { text: 'Before ' },
    { task: t24 },
    { text: ', the VPN sent all DNS to 10.0.0.2. ' },
    { task: t24 },
    { text: ' then left a command.' },
  ])
  for (const text of ['t3 up starts T3 Code', 'see t24.md', '/tmp/t24/x', 'v1.t24', 'at24', 't24x']) {
    expect(taskParts(text, tasks)).toEqual([{ text }])
  }
  expect(taskParts('t24', undefined)).toEqual([{ text: 't24' }])
})
