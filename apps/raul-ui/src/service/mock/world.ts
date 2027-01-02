// SPDX-License-Identifier: GPL-3.0-only
/* The made-up world that the jobs of the mock read and change: three Instances with their Profiles. All names are invented. A change is
   tried on a copy of the Instance: what it says is the plan, and the copy takes the place of the Instance when the plan is applied. */
import type { InstanceUndoOutcome } from '../jobs.gen'
import type { Failure } from '../types'
import type { Change } from './script'
import { refused } from './script'

/* a line of a Mod list, the highest priority first. A separator closes a group: the lines above it belong to it. */
export interface ModEntry { name: string; on: boolean; separator?: boolean }
/* a line of a Load order */
export interface PluginEntry { name: string; on: boolean; locked?: number }
export interface Profile {
  name: string
  mods: ModEntry[]
  plugins: PluginEntry[]
  lod: Lod
  /* the game settings that are not as in a new Profile */
  game?: Record<string, string>
  /* whether its files were never put together */
  unstaged?: boolean
}
/* the LOD settings that differ from the default, those before the last change, and what the last build was made from */
export interface Lod { set: Record<string, unknown>; before: Record<string, unknown> | null; built: string | null }
/* what a Mod folder holds. `needs` are the masters of its plugin, `packed` is the archive that is named like the plugin, and `answers` are
   those that its installer got. */
export interface Installed { files: string[]; packed?: Packed; plugin?: string; needs?: string[]; categories: number[]; generated?: boolean; answers?: Record<string, string[]> }
/* the files in an archive, and whether an `.override` file lies beside it */
export interface Packed { files: string[]; override?: boolean }
/* an archive in the downloads folder: the Mod in it, and the questions of its installer */
export interface Download {
  file: string
  size: number
  version: string
  from: string | null
  hidden?: boolean
  holds: Installed
  asks?: Question[]
}
export interface Question {
  step: string
  group: string
  one: boolean
  options: { name: string; description: string; files: string[]; recommended?: boolean }[]
}
export interface Instance {
  name: string
  folder: string
  installed: Record<string, Installed>
  downloads: Download[]
  /* the engine that plays it */
  engine: 'nv-rs' | 'original' | 'nvengine'
  /* what changes took away, the newest last */
  trash: { about: string; bytes: number }[]
  profiles: Profile[]
  /* the active Profile */
  selected: string | null
  /* the Instance as it was before each change that can be taken back, the newest last */
  history: { about: string; before: Instance }[]
}
/* the lists of a Profile under a name */
export interface SavedVersion { id: string; name: string; at: number; holds: { mods: ModEntry[]; plugins: PluginEntry[]; game: Record<string, string> } }
/* a backup of the lists of a Profile, a save with the plugins it was made with, and a backup of the saves */
export interface Backup { at: number; holds: SavedVersion['holds']; pinned?: boolean; withSaves?: boolean; mo2?: boolean }
export interface Save { name: string; at: number; player: string; size: number; needs: string[] }
export interface Kept { lists: Backup[]; saves: Save[]; copies: { id: string; at: number; saves: Save[] }[] }
/* a Profile as it ran well: when, which Mods and plugins were on, and how many changes its Instance had then */
export interface StablePoint { at: number; setup: string; changes: number }
export interface SetupRequest { folder?: string | null; game?: string | null; mo2?: string | null; profile?: string | null; package?: string | null; engine?: string | null }
export interface World {
  instances: Instance[]
  /* the versions of each Profile, the oldest first, and the one it is on; and its stable point (keyOf) */
  versions: Record<string, { all: SavedVersion[]; current: string | null }>
  stable: Record<string, StablePoint>
  /* how many versions were ever saved */
  saved: number
  /* the backups and the saves of each Profile (keyOf) */
  kept: Record<string, Kept>
  /* the name of the current Instance; empty while there is none */
  current: string
  /* whether an install of Tale of Two Wastelands stopped halfway */
  halfway: boolean
  /* whether the masterlist is on this machine */
  rules: boolean
  /* the tools that were fetched, and the Profiles (keyOf) that got the add-on of Raul */
  fetched: string[]
  given: string[]
  /* the files that were written beside the Instances */
  written: string[]
  /* the collections of Nexus Mods that were saved as a Mod list, and the answers of the player for the installers of a list's Mods */
  collections: string[]
  /* the saved lists that were deleted and can come back */
  deleted: string[]
  answers: Record<string, string[]>
  /* a setup that stopped: what it was asked, and how many of its steps are done */
  setup: { instance: string; request: SetupRequest; done: number } | null
  raul: Raul
}

/* Raul itself: its settings, whether it has a key of Nexus Mods and is signed in to Steam, its version with the one that is ready and the one before, and the
   versions of nv-rs, the newest first */
export interface Raul {
  folders: Record<'game.newvegas' | 'game.fallout3', string | null>
  channel: 'stable' | 'rolling'
  atStart: boolean
  backups: boolean
  key: boolean
  steam: boolean
  version: string
  ready: string | null
  previous: string | null
  engines: { active: string; previous: string | null; installed: string[] }
}

export const BASE = 'Demo Base.esm'
/* the settings file of this Raul */
export const FILE = '/home/demo/raul/config.toml'
const INSTALLED: Record<string, Installed> = {
  'Better Doors': {
    files: ['meshes/doors/porch.nif', 'textures/doors/wood.dds', 'Better Doors.esp'],
    packed: {
      files: ['textures/doors/iron.dds', 'textures/signs/shop.dds', 'textures/signs/road.dds'],
    },
    plugin: 'Better Doors.esp',
    needs: [BASE],
    categories: [2],
  },
  'Soft Weather': {
    files: ['textures/sky/clouds.dds', 'textures/doors/wood.dds', 'textures/doors/iron.dds'],
    categories: [1],
  },
  'Paper Maps': {
    files: ['textures/maps/paper.dds', 'Paper Maps.esp'],
    packed: {
      files: ['textures/signs/shop.dds', 'textures/signs/road.dds'],
      override: true,
    },
    plugin: 'Paper Maps.esp',
    needs: [BASE],
    categories: [3],
  },
  'Lantern Patch': {
    files: ['Lantern Patch.esp'],
    plugin: 'Lantern Patch.esp',
    needs: [BASE, 'Lantern Core.esm'],
    categories: [],
  },
  'Quiet Hills': {
    files: ['textures/sky/clouds.dds', 'Quiet Hills.esp'],
    plugin: 'Quiet Hills.esp',
    needs: [BASE],
    categories: [1],
  },
}
const DOWNLOADS: Download[] = [
  {
    file: 'Better Doors 1-4.7z',
    size: 5_400_000,
    version: '1.4',
    from: 'Better Doors',
    holds: { files: [], categories: [] },
  },
  {
    file: 'Lantern Core 2-0.7z',
    size: 18_200_000,
    version: '2.0',
    from: null,
    holds: {
      files: ['Lantern Core.esm', 'meshes/lantern/base.nif'],
      plugin: 'Lantern Core.esm',
      needs: [BASE],
      categories: [2],
    },
  },
  {
    file: 'Rainy Season 0-9.7z',
    size: 64_000_000,
    version: '0.9',
    from: null,
    holds: {
      files: ['Rainy Season.esp'],
      plugin: 'Rainy Season.esp',
      needs: [BASE],
      categories: [1],
    },
    asks: [
      {
        step: 'Rain',
        group: 'How much',
        one: true,
        options: [
          {
            name: 'Light',
            description: 'A shower now and then.',
            files: ['textures/rain/light.dds'],
            recommended: true,
          },
          {
            name: 'Heavy',
            description: 'It hardly stops.',
            files: ['textures/rain/heavy.dds'],
          },
        ],
      },
      {
        step: 'Extras',
        group: 'Also install',
        one: false,
        options: [
          {
            name: 'Puddles',
            description: 'Water stays on the ground.',
            files: ['meshes/rain/puddle.nif'],
          },
          {
            name: 'Grey sky',
            description: 'Darker clouds. Soft Weather has these too.',
            files: ['textures/sky/clouds.dds'],
          },
        ],
      },
    ],
  },
]
/* what the Instance knows as categories */
export const CATEGORIES: Record<number, string> = {
  1: 'Weather',
  2: 'Objects',
  3: 'Interface',
}
const on = (name: string): ModEntry => ({ name, on: true })
const off = (name: string): ModEntry => ({ name, on: false })
const separator = (label: string): ModEntry => ({ name: `${label}_separator`, on: false, separator: true })

const noLod = (): Lod => ({ set: {}, before: null, built: null })
function demo(): Instance {
  return {
    name: 'Demo',
    folder: '/games/instances/Demo',
    engine: 'nv-rs',
    installed: structuredClone(INSTALLED),
    downloads: structuredClone(DOWNLOADS),
    trash: [],
    profiles: [
      {
        name: 'Demo profile',
        mods: [
          on('Better Doors'),
          on('Soft Weather'),
          separator('Looks'),
          on('Paper Maps'),
          separator('Interface'),
          on('Lantern Patch'),
          off('Quiet Hills'),
        ],
        plugins: [
          { name: BASE, on: true },
          { name: 'Lantern Patch.esp', on: true },
          { name: 'Better Doors.esp', on: true, locked: 3 },
          { name: 'Paper Maps.esp', on: true },
        ],
        lod: noLod(),
      },
      {
        name: 'Testing',
        mods: [
          off('Soft Weather'),
          off('Paper Maps'),
        ],
        plugins: [
          { name: BASE, on: true },
        ],
        lod: noLod(),
      },
    ],
    selected: 'Demo profile',
    history: [],
  }
}
function spare(): Instance {
  return {
    name: 'Spare',
    folder: '/games/instances/Spare',
    engine: 'original',
    installed: {},
    downloads: [],
    trash: [],
    profiles: [
      emptyProfile('Empty profile'),
    ],
    selected: 'Empty profile',
    history: [],
  }
}
/* the one that is played with the engine of this project: a pack of textures, and a plugin of the script extender */
function trial(): Instance {
  return {
    ...spare(),
    name: 'Trial',
    folder: '/games/instances/Trial',
    engine: 'nvengine',
    installed: {
      'Sharp Walls': {
        files: ['textures/walls/brick.dds'],
        categories: [2],
      },
      'Rain Tweaks': {
        files: ['nvse/plugins/rain_tweaks.dll'],
        categories: [1],
      },
    },
    profiles: [
      {
        ...emptyProfile('Trial profile'),
        mods: [
          on('Sharp Walls'),
          on('Rain Tweaks'),
        ],
      },
    ],
    selected: 'Trial profile',
  }
}
export function emptyProfile(name: string): Profile {
  return {
    name,
    mods: [],
    lod: noLod(),
    plugins: [
      { name: BASE, on: true },
    ],
  }
}
/* one version of the demo Profile, from when it had a Mod more */
function firstVersion(): Pick<World, 'versions' | 'stable' | 'saved'> {
  const id = 'v1'
  return {
    versions: {
      'Demo/Demo profile': {
        current: null,
        all: [
          {
            id,
            name: 'Before the weather',
            at: 1_764_500_000,
            holds: {
              mods: [
                on('Better Doors'),
                on('Old Rain'),
                on('Paper Maps'),
              ],
              plugins: [
                { name: BASE, on: true },
                { name: 'Better Doors.esp', on: true },
                { name: 'Paper Maps.esp', on: true },
              ],
              game: {},
            },
          },
        ],
      },
    },
    stable: {},
    saved: 1,
  }
}
/* two backups of the demo Profile, and three saves: one was made with a plugin that is not there now */
function firstKept(): World['kept'] {
  const at = 1_764_600_000
  const save = (name: string, hours: number, needs: string[]): Save => ({
    name,
    needs,
    at: at + hours * 3600,
    player: 'Demo',
    size: 2_300_000 + hours * 1000,
  })
  return {
    'Demo/Demo profile': {
      lists: [
        {
          at,
          holds: {
            mods: [
              on('Better Doors'),
              off('Paper Maps'),
            ],
            plugins: [
              { name: BASE, on: true },
              { name: 'Better Doors.esp', on: true },
            ],
            game: {},
          },
        },
        {
          at: at - 90_000,
          mo2: true,
          holds: {
            mods: [
              on('Better Doors'),
            ],
            plugins: [
              { name: BASE, on: true },
            ],
            game: {},
          },
        },
      ],
      saves: [
        save('Save 1.fos', 1, [BASE, 'Old Rain.esp']),
        save('Save 2.fos', 5, [BASE, 'Better Doors.esp']),
        save('Save 3.fos', 30, [BASE, 'Better Doors.esp', 'Paper Maps.esp']),
      ],
      copies: [],
    },
  }
}
/* an Instance that nobody has made yet */
export function unmade(name: string, folder: string): Instance {
  return {
    ...spare(),
    name,
    folder,
    profiles: [],
    selected: null,
  }
}
/* `#first` after the address is a computer on which Raul runs for the first time */
export function newWorld(first = globalThis.location?.hash === '#first'): World {
  return {
    instances: first
      ? []
      : [
          demo(),
          spare(),
          trial(),
        ],
    current: first ? '' : 'Demo',
    setup: null,
    ...firstVersion(),
    kept: firstKept(),
    rules: false,
    fetched: [],
    given: [],
    written: [],
    collections: ['half-written'],
    deleted: [],
    answers: {},
    raul: {
      version: '0.4.0',
      ready: null,
      previous: null,
      engines: {
        active: '1.2.0',
        previous: '1.1.0',
        installed: ['1.2.0', '1.1.0', '1.0.0'],
      },
      folders: { 'game.newvegas': '/games/New Vegas', 'game.fallout3': null },
      channel: 'stable',
      atStart: true,
      backups: true,
      key: true,
      steam: true,
    },
    halfway: false,
  }
}

interface Refusal { failure: Failure }
export const isRefusal = (x: object): x is Refusal => 'failure' in x
const same = (a: string, b: string): boolean => a.toLowerCase() === b.toLowerCase()

export const keyOf = (at: Instance, lists: Profile): string => `${at.name}/${lists.name}`

/* what most requests start with; without a name the current Instance and the active Profile are meant */
export interface Of { instance?: string | null; profile?: string | null }
export function instanceOf(world: World, of: Of): Instance | Refusal {
  const name = of.instance ?? world.current
  if (!name) return refused('no Instance is set up: the settings know none; `raul setup` makes one')
  return world.instances.find((one) => same(one.name, name))
    ?? refused(`there is no Instance \`${name}\` in the settings; this demo has ${world.instances.map((one) => `\`${one.name}\``).join(' and ')}`)
}
export function profileNamed(at: Instance, name: string): Profile | Refusal {
  return at.profiles.find((one) => same(one.name, name)) ?? refused(`the Instance \`${at.name}\` has no Profile \`${name}\``)
}
/* the lists of the Profile that a request means */
export function profileOf(at: Instance, of: Of): Profile | Refusal {
  const name = of.profile ?? at.selected
  return name === null
    ? refused(`the Instance \`${at.name}\` has several Profiles and none is active: choose one`)
    : profileNamed(at, name)
}

/* why the plugins of a Profile cannot be read, and the job that changes it; null when they can */
export function notStaged(at: Instance, { name: profile, unstaged }: Profile): Refusal | null {
  return unstaged
    ? refused(`the Profile \`${profile}\` has no prepared mods, which the plugins are read from`, {
        job: 'profile_stage',
        request: { instance: at.name, profile },
      })
    : null
}

export type Changed = InstanceUndoOutcome
export function doneText(changes: string[], undo: boolean): string {
  if (!changes.length) return 'nothing to change'
  return [
    `done: ${changes.join('\n  ')}`,
    ...(undo
      ? ['undo with `raul instance undo`']
      : []),
  ].join('\n')
}

/* A change to an Instance: `edit` changes the copy and says what it did, one line each, or why it does not. */
export function onInstance<R extends Of, T>(
  world: World,
  edit: (at: Instance, request: R) => string[] | Refusal,
  outcome: (at: Instance, changes: string[], undo: boolean) => T,
  how: { undo?: boolean; looks?: string[]; steps?: string[] } = {},
): (request: R) => Change<T> | Refusal {
  return (request) => {
    const found = instanceOf(world, request)
    if (isRefusal(found)) return found
    const copy = structuredClone(found)
    const changes = edit(copy, request)
    if (!Array.isArray(changes)) return changes
    const undo = how.undo !== false && changes.length > 0
    return {
      ...how,
      changes,
      make: () => {
        if (undo) {
          copy.history.push({
            about: changes[0] ?? '',
            before: { ...found, history: [] },
          })
        }
        world.instances = world.instances.map((one) => one === found
          ? copy
          : one)
        return {
          value: outcome(copy, changes, undo),
          text: doneText(changes, undo),
        }
      },
    }
  }
}
/* the same for the many jobs that only say what they changed */
export function changing<R extends Of>(
  world: World,
  edit: (at: Instance, request: R) => string[] | Refusal,
  how: { undo?: boolean; looks?: string[]; steps?: string[] } = {},
): (request: R) => Change<Changed> | Refusal {
  return onInstance(world, edit, (at, changes, undo) => ({
    changes,
    profile: at.selected,
    report: null,
    undo,
  }), how)
}
/* the same for a change to one Profile */
export function onProfile<R extends Of>(
  world: World,
  edit: (lists: Profile, request: R, at: Instance) => string[] | Refusal,
): (request: R) => Change<Changed> | Refusal {
  return changing<R>(world, (at, request) => {
    const lists = profileOf(at, request)
    return isRefusal(lists)
      ? lists
      : edit(lists, request, at)
  })
}
