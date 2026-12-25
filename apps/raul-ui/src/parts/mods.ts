// SPDX-License-Identifier: GPL-3.0-only
/* The Mod list as the Installed page shows it. The job gives the entries with the highest priority first, and a separator closes the
   group above it; the page draws the separator as the head of its group. */
import type { OutcomeOf } from '../service'
import { plural } from './words'

export type ModLine = OutcomeOf<'mods_list'>['mods'][number]
export interface ModGroup {
  /** The label of its separator; null for the Mods below the last one, which are in no group. */
  label: string | null
  /** The entry of the separator in the list. */
  end: string | null
  /** The position of its first line; what is put there is the first of the group. */
  at: number | null
  mods: ModLine[]
}
export const isMod = (one: ModLine): boolean => one.state === 'enabled' || one.state === 'disabled'

export function groupsOf(lines: ModLine[]): ModGroup[] {
  const groups: ModGroup[] = []
  let mods: ModLine[] = []
  for (const one of lines) {
    if (one.kind === 'separator') {
      groups.push({
        label: one.group ?? one.name,
        end: one.name,
        at: (mods[0] ?? one).position,
        mods,
      })
      mods = []
    } else {
      mods.push(one)
    }
  }
  return mods.length || !groups.length
    ? [
        ...groups,
        {
          label: null,
          end: null,
          at: mods[0]?.position ?? null,
          mods,
        },
      ]
    : groups
}

/* The report of the conflicts comes as the rules of the mod manager write it and has no type here, so each part is looked at before
   it is used. */
function listAt(from: unknown, key: string): unknown[] {
  const found: unknown = typeof from === 'object' && from !== null
    ? Reflect.get(from, key)
    : null
  return Array.isArray(found)
    ? found
    : []
}
function textAt(from: unknown, key: string): string | null {
  const found: unknown = typeof from === 'object' && from !== null
    ? Reflect.get(from, key)
    : null
  return typeof found === 'string'
    ? found
    : null
}
/* What each Mod shares, one sentence for each other Mod. */
export function conflictsOf(report: unknown): Map<string, string[]> {
  /* by the winner and the loser: how many files */
  const counts = new Map<string, Map<string, number>>()
  for (const one of listAt(report, 'conflicts')) {
    const winner = textAt(Reflect.get(new Object(one), 'winner'), 'mod')
    if (winner === null) continue
    const losers = counts.get(winner) ?? new Map<string, number>()
    counts.set(winner, losers)
    for (const name of new Set(listAt(one, 'losers').map((loser) => textAt(loser, 'mod')))) {
      if (name !== null) losers.set(name, (losers.get(name) ?? 0) + 1)
    }
  }
  const lines = new Map<string, string[]>()
  const say = (name: string, line: string): void => {
    lines.set(name, [
      ...lines.get(name) ?? [],
      line,
    ])
  }
  for (const [winner, losers] of counts) {
    for (const [loser, n] of losers) {
      say(winner, `${plural(n, 'file')} also in ${loser}. ${winner} wins.`)
      say(loser, `${plural(n, 'file')} also in ${winner}. ${winner} wins.`)
    }
  }
  return lines
}
