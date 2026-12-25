// SPDX-License-Identifier: GPL-3.0-only
/* What the page Versions says about the files of a Profile. */
import type { OutcomeOf } from '../../service'

type Versions = OutcomeOf<'profile_versions_list'>
export type Version = Versions['versions'][number]

const FILES: [test: RegExp, words: string][] = [
  [/^modlist\.txt$/i, 'the mods and their order'],
  [/^(?:plugins|loadorder|lockedorder)\.txt$/i, 'the load order'],
  [/\.ini$/i, 'the game settings'],
  [/^profile\.json$/i, 'the switches of the profile'],
]
/* the files that differ in words, each once. A file without words keeps its name. */
export function differencesOf(files: Versions['differences']): string[] {
  return [
    ...new Set(files.map(({ file }) => FILES.find(([test]) => test.test(file))?.[1] ?? file)),
  ]
}
/* names in a sentence: a, b and c */
export function listed(words: string[]): string {
  return words.length > 1
    ? `${words.slice(0, -1).join(', ')} and ${words.at(-1)}`
    : words.join('')
}
