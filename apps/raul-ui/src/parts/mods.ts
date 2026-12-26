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
function at(from: unknown, key: string): unknown {
  return typeof from === 'object' && from !== null
    ? Reflect.get(from, key)
    : null
}
function listAt(from: unknown, key: string): unknown[] {
  const found = at(from, key)
  return Array.isArray(found)
    ? found
    : []
}
function textAt(from: unknown, key: string): string | null {
  const found = at(from, key)
  return typeof found === 'string'
    ? found
    : null
}
/* the rule of a file that an archive wins only through the `.override` file beside it */
const byOverrideFile = (one: unknown): boolean => textAt(one, 'rule') === 'override-file'

/* What each Mod shares, one sentence for each other Mod and each archive of it. `packed` is the report that was asked for with the
   archives, when that is another one than the report of the loose files. */
export function conflictsOf(loose: unknown, packed: unknown = loose): Map<string, string[]> {
  /* for each Mod what is said, and of how many files; `last` is the file that was counted last, because a file counts once */
  const counts = new Map<string, Map<string, { n: number; last: unknown }>>()
  function say(name: string, file: unknown, what: string): void {
    const lines = counts.get(name) ?? new Map<string, { n: number; last: unknown }>()
    counts.set(name, lines)
    const line = lines.get(what) ?? { n: 0, last: null }
    lines.set(what, line)
    if (line.last !== file) line.n++
    line.last = file
  }
  function read(file: unknown, whereOf: (side: unknown, name: string) => string): void {
    const won = at(file, 'winner')
    const winner = textAt(won, 'mod')
    if (winner === null) return
    const end = byOverrideFile(file)
      ? `${winner} wins through its .override file.`
      : `${winner} wins.`
    for (const lost of listAt(file, 'losers')) {
      const loser = textAt(lost, 'mod')
      /* two archives of one Mod are no conflict with another one */
      if (loser === null || loser === winner) continue
      say(winner, file, `also in ${whereOf(lost, loser)}. ${end}`)
      say(loser, file, `also in ${whereOf(won, winner)}. ${end}`)
    }
  }
  for (const file of listAt(loose, 'conflicts')) read(file, (_, name) => name)
  for (const file of listAt(at(packed, 'archives'), 'conflicts')) read(file, (side, name) => `${name} (${textAt(side, 'archive') ?? 'loose files'})`)
  return new Map([...counts].map(([name, lines]) => [
    name,
    [...lines].map(([what, { n }]) => `${plural(n, 'file')} ${what}`),
  ]))
}

/* The Mods that win through an `.override` file which the original game of this Profile does not read, with the reason. The end of the
   sentence comes from the report; there is none when the game reads such files. */
export function unreadOverrides(report: unknown): Map<string, string> {
  const archives = at(report, 'archives')
  const need = textAt(archives, 'override_files_need')
  const winners = need === null
    ? []
    : listAt(archives, 'conflicts').filter(byOverrideFile).flatMap((one) => textAt(at(one, 'winner'), 'mod') ?? [])
  return new Map(winners.map((name) => [name, `The original game reads .override files only with ${need}.`]))
}
