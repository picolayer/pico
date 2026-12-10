// What a profile measured, kept for comparing with the last release (profile/compare.ts): one
// file per profile and run, in out/profile/. Every number is better lower. A name ending in Ms is
// a time; any other is a count (of dropped frames, say).

import { mkdirSync, writeFileSync } from 'node:fs'
import type { TestInfo } from '@playwright/test'

export type Metrics = Record<string, number>

export function save(name: string, metrics: Metrics, info: TestInfo): void {
  mkdirSync('out/profile', { recursive: true })
  writeFileSync(`out/profile/${name}-${info.repeatEachIndex}.json`, JSON.stringify(metrics, null, 2))
}
