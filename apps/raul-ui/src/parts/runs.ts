// SPDX-License-Identifier: GPL-3.0-only
/* What the pages of test runs (Benchmarks, Stability) read of the legacy profile: its runs and its versions, the name a
   run goes by, the version filter of a history, and the tabs a page keeps in the legacy state. */
import { G } from '../made-up'

export interface BenchRun {
  vid?: string | null | undefined
  t: number
  avg: number
  low: number
  ft: number
  p99: number
  set?: unknown
  ex?: boolean | undefined
}
export interface StabRun {
  vid?: string | null | undefined
  t: number
  ok: boolean
  suite?: string | undefined
  cells: number
  crashes?: number | undefined
  hitches?: number | undefined
  mins?: number | undefined
  where?: string | undefined
  ex?: boolean | undefined
}
/* the attention dot of a tab */
export interface TabDot { sev: 'warn' | 'err'; why: string }
export interface RunVersion { id: string; t: number }
export interface RunProf {
  id: string
  name: string
  cur: string
  pending?: string | null | undefined
  stab: StabRun[]
  bench: BenchRun[]
  versions: RunVersion[]
  mods: { on: boolean }[]
  events: { t: number; label: string }[]
}

function isProf(x: unknown): x is RunProf {
  return typeof x === 'object' && x !== null && 'id' in x && 'name' in x && 'cur' in x
    && 'stab' in x && Array.isArray(x.stab) && 'bench' in x && Array.isArray(x.bench)
    && 'versions' in x && Array.isArray(x.versions) && 'mods' in x && Array.isArray(x.mods)
    && 'events' in x && Array.isArray(x.events)
}
/* the active profile, or null before there is one */
export function runProf(): RunProf | null {
  const p: unknown = G.P()
  return isProf(p)
    ? p
    : null
}
/* "Profile · Version" of a run; a version that is gone reads "earlier" */
export function runName(p: RunProf, r: { vid?: string | null | undefined }): string {
  const ver = p.versions.find((x) => x.id === r.vid)
  return `${p.name} · ${ver
    ? G.vName(ver)
    : 'earlier'}`
}
/* the versions of a history's filter: all of them, then newest first with the current one marked */
export function versionOptions(p: RunProf): [string, string][] {
  return [
    ['all', 'All versions'],
    ...p.versions.slice().sort((a, b) => b.t - a.t).map((x): [string, string] => [
      x.id,
      `${G.vName(x)}${x.id === p.cur
        ? ' (current)'
        : ''}`,
    ]),
  ]
}
/* the tab a page shows: the one kept in the legacy state when it is one of ids, else the first */
export function tabOf(page: string, ids: string[]): string {
  const cur = G.U.ptab?.[page]
  return ids.find((x) => x === cur) ?? ids[0] ?? ''
}
/* the dot on each tab that has notes to read, by tab id */
export function tabDots(page: string, ids: string[]): Record<string, TabDot> {
  const notes = G.NOTES()
  const dots: Record<string, TabDot> = {}
  for (const id of ids) {
    const mine = notes.filter((x) => x.tab === `${page}:${id}`)
    if (!mine.length) continue
    const sev = mine.some((x) => x.sev === 'err')
      ? 'err' as const
      : 'warn' as const
    dots[id] = {
      sev,
      why: `${mine.length} ${sev === 'err'
        ? 'problem'
        : 'warning'}${mine.length === 1
        ? ''
        : 's'}: ${mine.map((x) => x.text).join('; ')}`,
    }
  }
  return dots
}
