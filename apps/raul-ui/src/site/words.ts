// SPDX-License-Identifier: GPL-3.0-only
/* The words of the site. For progress they are those of the pages that tally writes (crates/tally/docs/SITE.md): somebody who
   comes from one to the other reads the same thing. */
import type { Counts, Feature, FeatureSet, Stage } from './data'

/* from what is not there to what is proven, the order of a legend and of a table */
export const STAGES: readonly Stage[] = [
  'not_built',
  'built',
  'tested',
  'proven',
]

export const STAGE_WORDS: Record<Stage, string> = {
  not_built: 'Not built',
  built: 'Built',
  tested: 'Tested',
  proven: 'Proven on Linux, Windows and macOS',
}

export const STAGE_MEANS: Record<Stage, string> = {
  not_built: 'You cannot use it here yet. Some of these features work another way, for example in an older program of the project; a note counts them.',
  built: 'You can use it. No automatic test checks it yet.',
  tested: 'You can use it, and an automatic test checks it.',
  proven: 'Its tests passed on all three systems.',
}

export function nOfM(counts: Counts): string {
  return `${counts.usable} of ${counts.total}`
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

/* the features of all sets, those that are not built first; inside a stage in the order of the document */
export function inOrder(sets: FeatureSet[]): { set: FeatureSet; feature: Feature }[] {
  const all = sets.flatMap((set) => set.features.map((feature) => ({ set, feature })))
  return STAGES.flatMap((stage) => all.filter((row) => row.feature.stage === stage))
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
