// SPDX-License-Identifier: GPL-3.0-only
/* The LOD settings and the steps of a build in words. A setting that is not here has the words of its job. */
import type { OutcomeOf } from '../service'
import { secondsOf } from './words'

type Option = Pick<OutcomeOf<'lod_settings_show'>['options'][number], 'key' | 'label' | 'help'>
type Took = OutcomeOf<'lod_generate'>['steps'][number]

export const SETTINGS: Record<string, [label: string, help: string] | undefined> = {
  'worlds': ['Worlds', 'The worlds to build, by editor id, with commas between them. Empty builds every world with land.'],
  'output.terrain': ['Terrain', 'Build distant land.'],
  'output.land_textures': ['Land textures', 'Build the colours of distant land.'],
  'output.water': ['Water', 'Build water surfaces into distant land.'],
  'output.objects': ['Objects', 'Build distant buildings and other large objects.'],
  'output.trees': ['Trees', 'Build distant trees.'],
  'trees.density': ['Tree density', 'The share of the distant trees that are built. Less is smaller and faster to build.'],
  'inclusion.exclude_plugins': ['Leave out plugins', 'Objects from these plugins stay out.'],
  'inclusion.only_plugins': ['Only these plugins', 'Only objects from these plugins are built.'],
  'inclusion.exclude_records': ['Leave out records', 'Records by their ids stay out.'],
  'inclusion.exclude_models': ['Leave out models', 'Models whose path matches stay out. A star stands for any text; a broad pattern can leave out everything.'],
  'threads': ['Workers', 'How many parts are built at once. Empty lets the computer decide. It never changes the result.'],
  'memory_cap_mib': ['Memory limit (MiB)', 'The most that a whole build may use. One that needs more is refused at its start, and says how much is enough. Empty sets no limit.'],
  'memory_mib': ['Memory for the land (MiB)', 'A wish and not a limit: fewer blocks of land are built at once to stay near it. A build is refused only when the plugins alone need more. To hold a whole build to a number, set the memory limit.'],
  'allow_in_repo': ['Allow output in a git folder', 'For an instance that lies inside a git folder.'],
  'objects.drop_under_terrain': ['Leave out object faces under the land', 'Nobody sees them, and the files get smaller. A face that was meant to show through the land goes too.'],
  'objects.drop_under_water': ['Leave out object faces under the water', 'The files get smaller. A face seen through clear water goes too.'],
  'objects.far_glow': ['Lit windows and signs glow from far', 'Off builds distant objects without glow, as the far view of the game has them.'],
  'terrain.drop_under_water': ['Leave out land faces deep under the water', 'How far below the water, in units of the game. Empty keeps every face.'],
  'terrain.drop_unseen': ['Leave out land that nobody sees', 'How far above the ground an eye can be, in units of the game; more keeps more. Land behind other land goes, and a build takes longer. It needs all four levels of land, 4, 8, 16 and 32, and a build here always makes all four. Empty keeps everything.'],
  'terrain.exclude_plugins': ['Leave out the land of plugins', 'Distant land looks there as the plugins before them left it. Their buildings and other objects stay.'],
  'terrain.only_plugins': ['Only the land of these plugins', 'Name the plugin that the world comes from too, or the rest of the world has no distant land. Empty takes the land of every plugin.'],
  'terrain.water_walls': ['Water walls', 'A wall along the edge of distant water, so that no gap shows beside the land.'],
  'terrain.water_shared_vertices': ['Shared water corners (experimental)', 'Not proven in the game yet: turn it on only to look at the result.'],
  'terrain.water_polygons': ['Water polygons (experimental)', 'Not proven in the game yet: turn it on only to look at the result.'],
  'terrain.texture_scales': ['How often a land texture repeats', 'The id of a record and a number, like 0012AB34=2, with commas between them.'],
  'output.pack': ['Pack the LOD into one archive', 'One archive and a small plugin in place of loose files. Without JIP LN the game may still show its own distant land.'],
}
/* A setting in words. Those of a level have the same name for each of the four, so the level is said too. */
export function wordsOf(option: Option): [label: string, help: string] {
  const known = SETTINGS[option.key]
  if (known) return known
  const level = /^levels\.(\d+)\./.exec(option.key)?.[1]
  const label = option.label || option.key
  return [
    level && option.label
      ? `${label}, level ${level}`
      : label,
    option.help ?? '',
  ]
}
/* the steps of a build, by the names that its progress gives them */
export const STEPS: Record<string, string | undefined> = {
  'lod.read_plugins': 'Reading your mods',
  'lod.terrain': 'Terrain',
  'lod.objects': 'Objects',
  'lod.trees': 'Trees',
  'lod.pack': 'Packing',
  'lod.manifest': 'Writing the list of files',
  'lod.add_mod': 'Adding the mod',
}
/* the steps that only the end of a build names; the parts of a step, such as objects.models, belong to it */
const TOOK: Record<string, string | undefined> = {
  setup: 'Looking at the output folder',
  assets_index: 'Listing the files',
  memory: 'Counting the memory it needs',
}
const PLACES = 'terrain.places'
/* What the last build took: each step with its words, its time, and what else there is to say of it. */
export function tookOf(steps: readonly Took[]): { name: string; time: string; more?: string | undefined }[] {
  const all = new Map<string, number>()
  let unseen = 0
  for (const { step, wall_ms } of steps) {
    const [name = step] = step.split('.')
    all.set(name, (all.get(name) ?? 0) + wall_ms)
    if (step === PLACES) unseen += wall_ms
  }
  return Array.from(all, ([name, ms]) => ({
    name: TOOK[name] ?? STEPS[`lod.${name}`] ?? name,
    time: secondsOf(ms),
    ...name === 'terrain' && unseen && { more: `${secondsOf(unseen)} of it to find the land that nobody sees` },
  }))
}
export const NEEDS: Record<string, string | undefined> = {
  not_installed: 'which is not installed',
  not_enabled: 'which is not switched on',
  left_out: 'which is left out itself',
}
