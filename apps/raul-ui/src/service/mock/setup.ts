// SPDX-License-Identifier: GPL-3.0-only
/* The made-up setup of an Instance: the plan with a line for each step, a stop that keeps what is made, going on and starting over. */
import type { SetupOutcomeStepEnded } from '../jobs.gen'
import type { Failure } from '../types'
import type { Changes } from './script'
import type { Instance, Of, SetupRequest, World } from './world'
import { refused } from './script'
import { emptyProfile, FILE, instanceOf, isRefusal, unmade } from './world'

const PINNED = 'by the LOOT rules that Raul pins, which are downloaded first when they are not here'
const GAME = '/games/New Vegas'

/* The Instance that a setup makes: one of the settings, or a new one in a folder that no other Instance shares. */
function madeBy(world: World, request: SetupRequest & Of): Instance | { failure: Failure } {
  const { instance, folder } = request
  if (!folder) return instanceOf(world, request)
  if (!instance) return refused('--folder is for a new Instance, which needs a name; add --instance <name>')
  const inside = (one: string, other: string): boolean => `${one}/`.startsWith(`${other}/`)
  const near = world.instances.find((one) => inside(one.folder, folder) || inside(folder, one.folder))
  if (world.instances.some((one) => one.name.toLowerCase() === instance.toLowerCase())) return refused(`there is already an Instance \`${instance}\``)
  if (near) return refused(`the Instance \`${near.name}\` is in ${near.folder}; choose another folder`)
  return inside(folder, GAME)
    ? refused(`${folder} is inside the copy of the game; choose another folder`)
    : unmade(instance, folder)
}
/* the steps of a setup, each with its line of the plan */
function stepsFor(at: Instance, request: SetupRequest): [id: string, what: string][] {
  const profile = request.profile ?? 'Default'
  return [
    request.mo2
      ? ['import-mo2', `import the Profile \`${profile}\` of ${request.mo2} as the Instance \`${at.name}\` in ${at.folder}: 3 Mods and their order`]
      : ['init', `make the Instance \`${at.name}\` in ${at.folder} for the Steam copy of the game in ${request.game}`],
    ...(request.mo2
      ? []
      : [
['profile', `make the empty Profile \`${profile}\``] satisfies [string, string],
        ]),
    ['target', `play it with the engine \`${request.engine ?? 'nv-rs'}\``],
    ...(request.package
      ? [
          ['ttw', `install Tale of Two Wastelands from ${request.package}`] satisfies [string, string],
        ]
      : []),
    ['stage', 'prepare the mods of the Profile, with the add-ons of Raul that go with the mods'],
    ['sort', `sort the Load order ${PINNED}`],
    ['verify', `check the Instance, also ${PINNED}`],
  ]
}
function fill(at: Instance, request: SetupRequest): void {
  const profile = emptyProfile(request.profile ?? 'Default')
  if (request.mo2) {
    for (const name of ['Old Fences', 'Old Lamps', 'Old Roads']) {
      at.installed[name] = {
        files: [`textures/${name.toLowerCase().replace(' ', '/')}.dds`],
        categories: [],
      }
      profile.mods.push({ name, on: true })
    }
  }
  at.profiles = [profile]
  at.selected = profile.name
  at.engine = request.engine === 'original'
    ? 'original'
    : 'nv-rs'
}

export function setupChanges(world: World): Changes {
  return {
    setup(request) {
      const at = madeBy(world, request)
      if (isRefusal(at)) return at
      const list = (): void => {
        if (world.instances.includes(at)) return
        world.instances.push(at)
        world.current = at.name
      }
      const open = world.setup?.instance === at.name
        ? world.setup
        : null
      const more = request.resume || request.restart
      if (more && !open) return refused(`${at.folder} holds no unfinished setup (there is no setup journal)`)
      if (request.restart) {
        return {
          changes: [`remove the Instance \`${at.name}\` in ${at.folder} and everything in it: ${open?.done ?? 0} of ${stepsFor(at, open?.request ?? {}).length} steps of its setup were done`],
          make: () => {
            world.setup = null
            return {
              value: {
                instance: at.name,
                folder: at.folder,
                removed: true,
                steps: [],
                findings: [],
                notes: [],
              },
              text: `removed the Instance \`${at.name}\``,
            }
          },
        }
      }
      if (!more && !request.game) return refused('say with --game which copy of the game the Instance is for')
      if (!more && at.profiles.length) return refused(`${at.folder} holds an Instance already`)
      if (!more && request.game !== GAME) return refused(`there is no copy of the game in ${request.game}`)
      const asked = open && more
        ? open.request
        : request
      const steps = stepsFor(at, asked)
      const before = more
        ? open?.done ?? 0
        : 0
      const left = steps.slice(before)
      return {
        looks: ['checking the copy of the game', 'looking what is there'],
        steps: left.map(([, what]) => what.split(/[,:]/)[0]?.replaceAll('`', '') ?? what),
        changes: [
          ...(request.folder
            ? [`add the Instance \`${at.name}\` in ${at.folder} to the settings (${FILE}), as the current one`]
            : []),
          ...left.map(([, what]) => what),
        ],
        stopped: () => {
          list()
          world.setup = {
            instance: at.name,
            request: asked,
            done: Math.min(before + 1, steps.length - 1),
          }
        },
        make: () => {
          list()
          fill(at, asked)
          world.setup = null
          world.rules = true
          return {
            value: {
              instance: at.name,
              folder: at.folder,
              profile: at.selected,
              removed: false,
              verified: true,
              findings: [],
              notes: [],
              steps: steps.map(([step, what], i): SetupOutcomeStepEnded => ({
                step,
                what,
                state: i < before
                  ? 'done-before'
                  : 'done',
              })),
            },
            text: `the Instance \`${at.name}\` is ready to play, with the Profile \`${at.selected}\``,
          }
        },
      }
    },
  }
}
