// SPDX-License-Identifier: GPL-3.0-only
/* The words of the site. For progress they are those of the pages that tally writes (crates/tally/docs/SITE.md): somebody who
   comes from one to the other reads the same thing. */
import type { Block, Capability, Counts, Feature, FeatureSet, GuidePage, Inline, Stage, Track } from './data'

/* from what is not there to what is proven, the order of a table; a bar and a legend have the most done first */
export const STAGES: readonly Stage[] = [
  'not_built',
  'built',
  'tested',
  'proven',
]

export const MOST_DONE_FIRST: readonly Stage[] = [...STAGES].reverse()

export const STAGE_WORDS: Record<Stage, string> = {
  not_built: 'Still to build',
  built: 'Built',
  tested: 'Tested',
  proven: 'Proven',
}

/* a stage inside a sentence, complete for somebody who sees no legend */
const IN_WORDS: Record<Stage, string> = {
  not_built: 'still to build',
  built: 'built',
  tested: 'tested',
  proven: 'proven on Linux, Windows and macOS',
}

/* what stands in the place of the numbers of a track that has no feature */
export const NO_LIST = 'The list of features is being made'

export const STAGE_MEANS: Record<Stage, string> = {
  not_built: 'You cannot use it here yet. Some of these features work another way, for example in an older program of the project; a note counts them.',
  built: 'You can use it. No automatic test checks it yet.',
  tested: 'You can use it, and an automatic test checks it.',
  proven: 'Its tests passed on Linux, Windows and macOS.',
}

export function nOfM(counts: Counts): string {
  return `${counts.usable} of ${counts.total}`
}

/* rounded down, so 100 is all of them */
export function percent(counts: Counts): number {
  return counts.total
    ? Math.floor(counts.usable * 100 / counts.total)
    : 0
}

/* the counts in words, for somebody who does not see them */
export function describe(name: string, counts: Counts): string {
  const parts = [
    ...MOST_DONE_FIRST.map((stage) => `${counts[stage]} ${IN_WORDS[stage]}`),
    ...notes(counts),
  ]
  return `${name}: ${nOfM(counts)}. ${parts.join(', ')}.`
}

/* what stands under a bar, when there is something to say */
export function notes({ needs_game: game, works_another_way: way }: Counts): string[] {
  return [
    game > 0 && `${game} ${game === 1
      ? 'needs'
      : 'need'} the game to prove`,
    way > 0 && `${way} ${way === 1
      ? 'works'
      : 'work'} another way`,
  ].filter((note) => note !== false)
}

export function stageOf(feature: Feature): string {
  return feature.later
    ? `${STAGE_WORDS[feature.stage]}, later`
    : STAGE_WORDS[feature.stage]
}

/* what stands next to the stage of a feature */
export function hints(feature: Feature): string[] {
  return [
    feature.reach !== undefined && 'Works in the old programs',
    feature.reach === undefined && feature.works_another_way && 'Works another way',
    feature.needs_game && 'Needs the game to prove',
  ].filter((hint) => typeof hint === 'string')
}

/* those that are not built first; inside a stage in the order they came in */
function byStage<T extends { feature: Feature }>(rows: T[]): T[] {
  return STAGES.flatMap((stage) => rows.filter((row) => row.feature.stage === stage))
}

/* the features of a group */
export function inOrder(features: Feature[]): Feature[] {
  return byStage(features.map((feature) => ({ feature }))).map((row) => row.feature)
}

/* the features of the tracks whose code came from a source, each with its part; no id asks for the project's own work */
export function fromSource(tracks: Track[], id: string | undefined): { track: Track; part: Capability; set: FeatureSet; feature: Feature }[] {
  return byStage(tracks.flatMap((track) => track.capabilities.flatMap((part) => part.feature_sets.flatMap((set) =>
    set.features.filter((feature) => feature.ported_from === id).map((feature) => ({
      track,
      part,
      set,
      feature,
    }))))))
}

/* the title of an issue for a reader: `feat(raul): sort the plugins` is `Sort the plugins` */
export function plainTitle(title: string): string {
  const plain = title.replace(/^[a-z]+(?:\([^)]*\))?!?:\s+/, '')
  return plain.charAt(0).toUpperCase() + plain.slice(1)
}

export function count(n: number, one: string, many = `${one}s`): string {
  return `${n} ${n === 1
    ? one
    : many}`
}

/* `2026-12-25` is `25 December 2026` */
export function day(date: string): string {
  const [year, month, dayOfMonth] = date.split('-').map(Number)
  if (!year || !month || !dayOfMonth) return date
  const at = new Date(Date.UTC(year, month - 1, dayOfMonth))
  return at.toLocaleDateString('en-GB', {
    day: 'numeric',
    month: 'long',
    year: 'numeric',
    timeZone: 'UTC',
  })
}

export function size(bytes: number): string {
  const units = ['bytes', 'KB', 'MB', 'GB']
  let [value, unit] = [bytes, 0]
  while (value >= 1000 && unit < units.length - 1) [value, unit] = [value / 1000, unit + 1]
  return `${unit && value < 100
    ? value.toFixed(1)
    : Math.round(value)} ${units[unit]}`
}

/* the summary of a feature page as a sentence for a player: without the command in brackets at its end, and with a capital */
export function forPlayers(summary: Inline[]): Inline[] {
  const open = summary.map((one) => typeof one === 'string' && one.endsWith('(')).lastIndexOf(true)
  const [command, close] = summary.slice(open + 1)
  const cut = open >= 0 && typeof command !== 'string' && command?.is === 'code' && typeof close === 'string' && close.startsWith(')')
  const words = cut
    ? [
        ...summary.slice(0, open),
        `${String(summary[open]).slice(0, -1).trimEnd()}${close.slice(1)}`,
      ]
    : [
        ...summary,
      ]
  const [first] = words
  if (typeof first === 'string') words[0] = first.charAt(0).toUpperCase() + first.slice(1)
  return words
}

/* the words of a line without its links and marks */
export function plain(inlines: Inline[]): string {
  return inlines.map((one) => typeof one === 'string'
    ? one
    : one.is === 'code'
      ? one.text
      : plain(one.in)).join('')
}

function wordsOf(one: Block): string {
  switch (one.is) {
    case 'heading':
    case 'paragraph':
      return plain(one.in)
    case 'code':
      return one.text
    case 'list':
      return one.items.flat().map(wordsOf).join('\n')
    case 'table':
      return [one.head, ...one.rows].flat().map(plain).join('\n')
    case 'quote':
      return one.in.map(wordsOf).join('\n')
    case 'line':
      return ''
  }
}

/* everything that a page of the guide says, in small letters, to search in */
export function textOf(page: GuidePage): string {
  return [
    page.title,
    plain(page.summary),
    ...page.text.map(wordsOf),
  ].join('\n').toLowerCase()
}
