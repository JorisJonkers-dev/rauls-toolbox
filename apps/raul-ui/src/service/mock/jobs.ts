// SPDX-License-Identifier: GPL-3.0-only
/* The made-up runs of the jobs that Raul has. Every mod, plugin, folder and message here is invented; the shapes are those of
   the real jobs, and the compiler checks them. A job without a script here is still described; its run says that the demo has no
   answer for it. */
import type { DoctorOutcome, DoctorOutcomeCommandReady, DoctorOutcomeFindingOut } from '../jobs.gen'
import type { OutcomeOf, RequestOf } from '../types'
import type { Changes, End, Scripts, Step } from './script'
import type { Of, World } from './world'
import { backupChanges, backupReads } from './backups'
import { listChanges, listReads } from './lists'
import { lodChanges, lodReads } from './lod'
import { modChanges, modReads } from './mods'
import { pluginChanges, pluginReads } from './plugins'
import { profileChanges, profileReads } from './profiles'
import { raulChanges, raulReads } from './raul'
import { stepsOf } from './script'
import { setupChanges } from './setup'
import { systemChanges, systemReads } from './system'
import { toolChanges, toolReads } from './tools'
import { ttwChanges, ttwReads } from './ttw'
import { versionChanges, versionReads } from './versions'
import { instanceOf, isRefusal, notStaged, profileOf } from './world'

const FINDINGS: DoctorOutcomeFindingOut[] = [
  {
    code: 'loadorder.missing-master',
    severity: 'error',
    subject: 'Lantern Patch.esp',
    message: 'Needs Lantern Core.esm, which is not in the load order. Install Lantern Core or disable this plugin.',
  },
  {
    code: 'extender.version-unknown',
    severity: 'warning',
    subject: 'script extender',
    message: 'The version cannot be read. Install the script extender again.',
  },
  {
    code: 'game.no-backup',
    severity: 'info',
    subject: 'game folder',
    message: 'There is no copy of the game folder. Make one that you can restore.',
  },
]
/* how the tools beside the game and the Mods of the Instance Trial stand with nvengine, as the real report has it, the most serious first */
const STANDINGS = [
  {
    id: 'enb',
    name: 'ENB',
    place: 'game',
    files: ['d3d9.dll', 'enbseries.ini'],
    verdict: 'only-original',
    words: 'only with the original game',
    says: 'it draws its effects into the picture of the original program: shade in corners, glow and other colours. It is planned for this engine and not finished',
    to_do: 'to have what only the original game gives, play this Profile with it: `raul play --engine original`',
    planned: true,
    source: 'http://enbdev.com/',
  },
  {
    id: 'extender-plugin',
    name: 'rain_tweaks.dll',
    place: 'mod',
    mod: 'Rain Tweaks',
    files: ['nvse/plugins/rain_tweaks.dll'],
    verdict: 'not-known',
    words: 'not known',
    says: 'it is a plugin of the script extender that Raul has no page about. The engine loads no such library, so what it does is missing here',
  },
  {
    id: 'textures',
    name: 'Sharp Walls',
    place: 'mod',
    mod: 'Sharp Walls',
    files: [],
    verdict: 'works-in-part',
    words: 'works in part',
    says: 'its textures and models are used like those of the game, and the last mod wins. The engine draws their colours, and not yet their gloss, glow and reflections. This is expected: nobody has tried it with this engine yet',
    expected: true,
    source: 'https://example.org/sharp-walls',
  },
  {
    id: 'dxvk',
    name: 'DXVK',
    place: 'game',
    files: ['dxvk.conf'],
    verdict: 'not-needed',
    words: 'not needed',
    says: 'it makes the original program draw through Vulkan, and the engine does that by itself. It does no harm and may stay for the original game',
    source: 'https://performance.moddinglinked.com/falloutnv.html',
  },
]
/* those that are there for this Profile; null when another engine plays it */
function standingsIn(world: World, of: Of): typeof STANDINGS | null {
  const at = instanceOf(world, of)
  if (isRefusal(at) || at.engine !== 'nvengine') return null
  const lists = profileOf(at, of)
  return isRefusal(lists)
    ? null
    : STANDINGS.filter((one) => one.mod === undefined || lists.mods.some(({ name, on }) => name === one.mod && on))
}
const CHECKS = [
  'Reading the game folder',
  'Reading the mods',
  'Reading the load order',
  'Checking the script extender',
  'Checking the engine',
]
const RANK = ['info', 'warning', 'error']

/* the findings about this Profile. The plugin that needs another one is a problem until that one is there. */
function foundIn(world: World, of: Of): DoctorOutcomeFindingOut[] | End<never> {
  const at = instanceOf(world, of)
  if (isRefusal(at)) return at
  const lists = profileOf(at, of)
  if (isRefusal(lists)) return lists
  const has = (name: string): boolean => lists.plugins.some((one) => one.name === name && one.on)
  const found = FINDINGS.filter((f) => f.code !== 'loadorder.missing-master' || (has(f.subject) && !has('Lantern Core.esm')))
  const only = standingsIn(world, of)?.filter((one) => one.verdict === 'only-original') ?? []
  return only.length
    ? [
        ...found,
        {
          code: 'nvengine.mods',
          severity: 'warning',
          subject: lists.name,
          message: `${only.length} Mod or tool of this Profile works only with the original game: ${only.map((one) => one.name).join(', ')}. This does not stop a start with \`nvengine\`. The report says of each what is missing`,
        },
      ]
    : found
}
function summary(found: DoctorOutcomeFindingOut[]): DoctorOutcome['summary'] {
  const count = (severity: string): number => found.filter((f) => f.severity === severity).length
  return {
    errors: count('error'),
    warnings: count('warning'),
    info: count('info'),
    worst: count('error')
      ? 'error'
      : 'warning',
    findings: found,
  }
}
const lines = (found: DoctorOutcomeFindingOut[]): string => found.map((f) => `${f.severity}\t${f.code}\t${f.subject}: ${f.message}`).join('\n')

/* whether the plugins of this Profile can be read, which a sort needs */
function sortable(world: World, of: Of): DoctorOutcomeCommandReady {
  const command = 'raul sort'
  const at = instanceOf(world, of)
  const lists = isRefusal(at)
    ? at
    : profileOf(at, of)
  const no = isRefusal(at)
    ? at
    : isRefusal(lists)
      ? lists
      : notStaged(at, lists)
  return no
    ? {
        command,
        state: 'refused',
        says: no.failure.summary,
        first: no.failure.first ?? null,
      }
    : { command, state: 'ready', says: '143 plugins' }
}

function* doctor(world: World, request: RequestOf<'doctor'>): Generator<Step, End<OutcomeOf<'doctor'>>, void> {
  if (request.base && (request.instance || request.profile)) {
    return {
      failure: { kind: 'invalid', summary: 'a base copy is checked by itself: give a base, or an Instance and a Profile, not both' },
    }
  }
  const all = foundIn(world, request)
  if (!Array.isArray(all)) return all
  yield* stepsOf(CHECKS)
  const mods = standingsIn(world, request)
  const fail_on = request.fail_on ?? 'error'
  const found = all.some((f) => RANK.indexOf(f.severity) >= RANK.indexOf(fail_on))
  return {
    value: {
      target: request.base ? 'base' : 'instance',
      fail_on,
      found,
      summary: summary(all),
      report: mods && {
        nvengine: {
          engine: 'nvengine',
          mods: mods.map((one) => ({
            more_files: 0,
            expected: false,
            planned: false,
            settings: [],
            rows: [],
            ...one,
          })),
        },
      },
      commands: request.base
        ? []
        : [
            {
              command: 'raul play',
              state: 'not-checked',
              says: 'the Doctor starts no engine to ask it; `raul play --dry-run` does',
            },
            sortable(world, request),
          ],
    },
    text: lines(all),
    exit: found ? 1 : 0,
  }
}

function* verify(world: World, request: RequestOf<'verify'>): Generator<Step, End<OutcomeOf<'verify'>>, void> {
  const all = foundIn(world, request)
  if (!Array.isArray(all)) return all
  yield* stepsOf([...CHECKS, 'Comparing the engine with its install record'])
  return {
    value: {
      fail_on: request.fail_on ?? 'error',
      verified: false,
      doctor: summary(all),
      nv_rs: { installed: false, verified: true, message: 'nv-rs is not installed' },
      launch_plan: null,
      report: null,
    },
    text: `not confirmed\n${lines(all)}`,
    exit: 3,
  }
}

const ROOT = '/games/New Vegas'
/* a copy in this folder, when its name is the one of a game */
function copyAt(root: string): OutcomeOf<'game_find'>['installs'] {
  const isThree = /fallout ?3/i.test(root)
  if (!isThree && !/new ?vegas/i.test(root)) return []
  return [
    {
      game: isThree
        ? 'fallout3'
        : 'new-vegas',
      store: root === ROOT
        ? 'steam'
        : 'folder',
      root,
      data_folder: `${root}/Data`,
      executable: `${root}/${isThree
        ? 'Fallout3.exe'
        : 'FalloutNV.exe'}`,
      version: isThree
        ? '1.7.0.3'
        : '1.4.0.525',
    },
  ]
}
function* gameFind(request: RequestOf<'game_find'>): Generator<Step, End<OutcomeOf<'game_find'>>, void> {
  const folders = request.path ?? []
  yield* stepsOf(folders.length
    ? folders
    : ['The usual places of this machine'])
  const installs = (folders.length
    ? folders
    : [ROOT]).flatMap(copyAt)
  return {
    value: { installs, looked_at: folders.length || 1 },
    text: installs.map((one) => `${one.root}\t${one.game}\t${one.version}`).join('\n'),
    exit: 0,
  }
}

/* the jobs that only read, and those that change something */
export function readsOf(world: World): Scripts {
  return {
    doctor: (request) => doctor(world, request),
    game_find: gameFind,
    verify: (request) => verify(world, request),
    ...profileReads(world),
    ...modReads(world),
    ...pluginReads(world),
    ...lodReads(world),
    ...toolReads(world),
    ...ttwReads(world),
    ...raulReads(world),
    ...versionReads(world),
    ...backupReads(world),
    ...systemReads(world),
    ...listReads(world),
  }
}
export function changesOf(world: World): Changes {
  return {
    ...profileChanges(world),
    ...modChanges(world),
    ...pluginChanges(world),
    ...lodChanges(world),
    ...toolChanges(world),
    ...ttwChanges(world),
    ...raulChanges(world),
    ...versionChanges(world),
    ...backupChanges(world),
    ...systemChanges(world),
    ...listChanges(world),
    ...setupChanges(world),
  }
}
