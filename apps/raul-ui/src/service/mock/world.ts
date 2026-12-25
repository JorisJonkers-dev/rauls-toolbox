// SPDX-License-Identifier: GPL-3.0-only
/* The made-up world that the jobs of the mock read and change: two Instances with their Profiles. All names are invented. A change is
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
}
/* what a Mod folder holds. `needs` are the masters of its plugin. */
export interface Installed { files: string[]; plugin?: string; needs?: string[]; categories: number[] }
export interface Instance {
  name: string
  folder: string
  installed: Record<string, Installed>
  profiles: Profile[]
  /* the active Profile */
  selected: string | null
  /* the Instance as it was before each change that can be taken back, the newest last */
  history: { about: string; before: Instance }[]
}
export interface World {
  instances: Instance[]
  /* the name of the current Instance */
  current: string
}

export const BASE = 'Demo Base.esm'
const INSTALLED: Record<string, Installed> = {
  'Better Doors': {
    files: ['meshes/doors/porch.nif', 'textures/doors/wood.dds', 'Better Doors.esp'],
    plugin: 'Better Doors.esp',
    needs: [BASE],
    categories: [2],
  },
  'Soft Weather': {
    files: ['textures/sky/clouds.dds', 'textures/doors/wood.dds'],
    categories: [1],
  },
  'Paper Maps': {
    files: ['textures/maps/paper.dds', 'Paper Maps.esp'],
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
const on = (name: string): ModEntry => ({ name, on: true })
const off = (name: string): ModEntry => ({ name, on: false })
const separator = (label: string): ModEntry => ({ name: `${label}_separator`, on: false, separator: true })

function demo(): Instance {
  return {
    name: 'Demo',
    folder: '/games/instances/Demo',
    installed: structuredClone(INSTALLED),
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
    installed: {},
    profiles: [
      emptyProfile('Empty profile'),
    ],
    selected: 'Empty profile',
    history: [],
  }
}
export function emptyProfile(name: string): Profile {
  return {
    name,
    mods: [],
    plugins: [
      { name: BASE, on: true },
    ],
  }
}
export function newWorld(): World {
  return {
    instances: [
      demo(),
      spare(),
    ],
    current: 'Demo',
  }
}

interface Refusal { failure: Failure }
export const isRefusal = (x: object): x is Refusal => 'failure' in x
const same = (a: string, b: string): boolean => a.toLowerCase() === b.toLowerCase()

/* what most requests start with; without a name the current Instance and the active Profile are meant */
export interface Of { instance?: string | null; profile?: string | null }
export function instanceOf(world: World, of: Of): Instance | Refusal {
  const name = of.instance ?? world.current
  return world.instances.find((one) => same(one.name, name))
    ?? refused(`there is no Instance \`${name}\` in the settings; this demo has ${world.instances.map((one) => `\`${one.name}\``).join(' and ')}`)
}
export function profileNamed(at: Instance, name: string): Profile | Refusal {
  return at.profiles.find((one) => same(one.name, name)) ?? refused(`the Instance \`${at.name}\` has no Profile \`${name}\``)
}
export function profileOf(at: Instance, of: Of): Profile | Refusal {
  const name = of.profile ?? at.selected
  return name === null
    ? refused(`the Instance \`${at.name}\` has several Profiles and none is active: choose one`)
    : profileNamed(at, name)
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
