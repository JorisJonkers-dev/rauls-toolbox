// SPDX-License-Identifier: GPL-3.0-only
/* How the mods and tools for the picture and the menus stand with nvengine, as the Doctor says it. The report has it only for an
   Instance that is played with that engine. The verdict and the sentences are those of the job. */
import { plainText } from '../service'
import { at, listAt, textAt } from './untyped'

/** One mod or tool with the engine. */
export interface Standing {
  name: string
  /** The folder name of the Mod that it is, or that it is in; null when it lies beside the game or in Overwrite. */
  mod: string | null
  /** Where it is, when that is not the Mod of its own name. */
  where: string
  kind: 'warn' | 'off' | 'info' | 'ok'
  badge: string
  says: string
  /** Whether only the original game has what it does. */
  original: boolean
  /** The public page about it. */
  source: string | null
}
/* a verdict that this build does not know looks like "not known" */
const KINDS: Record<string, Standing['kind'] | undefined> = {
  'only-original': 'warn',
  'works-in-part': 'info',
  'works': 'ok',
  'built-in': 'ok',
  'not-needed': 'ok',
}
/* What the player has to do, when it is that alone: this window has a button for it. */
const PLAY_ORIGINAL = 'raul play --engine original'

const capital = (text: string): string => text.charAt(0).toUpperCase() + text.slice(1)
function whereOf(place: string | null, mod: string | null, name: string): string {
  if (mod !== null) {
    return mod === name
      ? ''
      : `In ${mod}`
  }
  return place === 'overwrite'
    ? 'In Overwrite'
    : 'In the game folder'
}
/* what the Doctor says of each, the most serious first */
export function standingsOf(report: unknown): Standing[] {
  return listAt(at(report, 'nvengine'), 'mods').flatMap((one) => {
    const name = textAt(one, 'name')
    const verdict = textAt(one, 'verdict')
    if (name === null || verdict === null) return []
    const mod = textAt(one, 'mod')
    const toDo = textAt(one, 'to_do')
    const source = textAt(one, 'source')
    return [
      {
        name,
        mod,
        where: whereOf(textAt(one, 'place'), mod, name),
        kind: KINDS[verdict] ?? 'off',
        badge: capital(textAt(one, 'words') ?? verdict) + (at(one, 'expected') === true
          ? ', expected'
          : ''),
        says: [
          textAt(one, 'says'),
          toDo?.includes(PLAY_ORIGINAL)
            ? null
            : toDo,
        ].flatMap((text) => text
          ? `${capital(plainText(text))}.`
          : []).join(' '),
        original: verdict === 'only-original',
        source: source !== null && /^https?:\/\//.test(source)
          ? source
          : null,
      },
    ]
  })
}
