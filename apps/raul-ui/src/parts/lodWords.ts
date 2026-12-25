// SPDX-License-Identifier: GPL-3.0-only
/* The LOD settings and the steps of a build in words. The job names a setting by its key only; one that is not here yet shows its key. */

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
  'memory_mib': ['Memory budget (MiB)', 'A build that is expected to need more is refused.'],
  'allow_in_repo': ['Allow output in a git folder', 'For an instance that lies inside a git folder.'],
  'objects.drop_under_terrain': ['Leave out object faces under the land', 'Nobody sees them, and the files get smaller. A face that was meant to show through the land goes too.'],
  'objects.drop_under_water': ['Leave out object faces under the water', 'The files get smaller. A face seen through clear water goes too.'],
  'objects.far_glow': ['Lit windows and signs glow from far', 'Off builds distant objects without glow, as the far view of the game has them.'],
  'terrain.drop_under_water': ['Leave out land faces deep under the water', 'How far below the water, in units of the game. Empty keeps every face.'],
  'terrain.water_walls': ['Water walls', 'A wall along the edge of distant water, so that no gap shows beside the land.'],
  'terrain.water_shared_vertices': ['Shared water corners (experimental)', 'Not proven in the game yet: turn it on only to look at the result.'],
  'terrain.water_polygons': ['Water polygons (experimental)', 'Not proven in the game yet: turn it on only to look at the result.'],
  'terrain.texture_scales': ['How often a land texture repeats', 'The id of a record and a number, like 0012AB34=2, with commas between them.'],
  'output.pack': ['Pack the LOD into one archive', 'One archive and a small plugin in place of loose files. Without JIP LN the game may still show its own distant land.'],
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
export const NEEDS: Record<string, string | undefined> = {
  not_installed: 'which is not installed',
  not_enabled: 'which is not switched on',
  left_out: 'which is left out itself',
}
