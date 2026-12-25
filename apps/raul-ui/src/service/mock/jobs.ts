// SPDX-License-Identifier: GPL-3.0-only
/* The made-up runs of the jobs that Raul has. Every mod, plugin, folder and message here is invented; the shapes are those of
   the real jobs, and the compiler checks them. A job without a script here is still described; its run says that the demo has no
   answer for it. */
import type { DoctorOutcome, DoctorOutcomeFindingOut, LogsOutcomeLogRecord } from '../jobs.gen'
import type { OutcomeOf, RequestOf } from '../types'
import type { Changes, End, Scripts, Step } from './script'
import type { Of, World } from './world'
import { lodChanges, lodReads } from './lod'
import { modChanges, modReads } from './mods'
import { pluginChanges, pluginReads } from './plugins'
import { profileChanges, profileReads } from './profiles'
import { raulChanges, raulReads } from './raul'
import { failed, refused, stepsOf } from './script'
import { ttwChanges, ttwReads } from './ttw'
import { instanceOf, isRefusal, profileOf } from './world'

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
    message: 'There is no copy of the game folder. Make one to go back to.',
  },
]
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
  return FINDINGS.filter((f) => f.code !== 'loadorder.missing-master' || (has(f.subject) && !has('Lantern Core.esm')))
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

function* doctor(world: World, request: RequestOf<'doctor'>): Generator<Step, End<OutcomeOf<'doctor'>>, void> {
  if (request.base && (request.instance || request.profile)) {
    return {
      failure: { kind: 'invalid', summary: 'a base copy is checked by itself: give a base, or an Instance and a Profile, not both' },
    }
  }
  const all = foundIn(world, request)
  if (!Array.isArray(all)) return all
  yield* stepsOf(CHECKS)
  const fail_on = request.fail_on ?? 'error'
  const found = all.some((f) => RANK.indexOf(f.severity) >= RANK.indexOf(fail_on))
  return {
    value: {
      target: request.base ? 'base' : 'instance',
      fail_on,
      found,
      summary: summary(all),
      report: null,
      commands: request.base
        ? []
        : [
            { command: 'raul sort', state: 'ready', says: '143 plugin(s)' },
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
function* gameFind(request: RequestOf<'game_find'>): Generator<Step, End<OutcomeOf<'game_find'>>, void> {
  const folders = request.path ?? []
  yield* stepsOf([...folders, 'The usual places of this machine'])
  return {
    value: {
      installs: [
        {
          game: 'new-vegas',
          store: 'steam',
          root: ROOT,
          data_folder: `${ROOT}/Data`,
          executable: `${ROOT}/FalloutNV.exe`,
          version: '1.4.0.525',
        },
      ],
      looked_at: folders.length + 1,
    },
    text: `${ROOT}\tnew-vegas\t1.4.0.525`,
    exit: 0,
  }
}

const RUN = 'demo-run'
const SAID: [LogsOutcomeLogRecord['level'], string, string | null][] = [
  ['info', 'the game started', null],
  ['info', 'a mod was loaded', 'lantern-core'],
  ['warn', 'a texture is larger than it needs to be', 'better-doors'],
  ['info', 'a save was written', null],
  ['error', 'a script stopped', 'lantern-patch'],
]
function record(n: number): LogsOutcomeLogRecord {
  const [level, msg, mod] = SAID[n % SAID.length] ?? ['info', 'nothing happened', null]
  return {
    ts: new Date(Date.UTC(2026, 0, 1, 12, 0, n)).toISOString(),
    level,
    msg,
    mod,
    run_id: RUN,
    seq: n,
  }
}
function line(r: LogsOutcomeLogRecord): string {
  return `${r.ts} ${r.level.padEnd(5)} ${r.msg}${r.mod
    ? ` mod=${r.mod}`
    : ''}`
}

function* logs(request: RequestOf<'logs'>): Generator<Step, End<OutcomeOf<'logs'>>, void> {
  if (request.filter || request.since || request.count_by?.length) {
    return refused('this demo shows made-up records and cannot filter or count them')
  }
  if (request.run && request.run !== 'last' && request.run !== 'all' && !RUN.startsWith(request.run)) {
    return failed(`there is no run \`${request.run}\`; this demo has one, \`${RUN}\``)
  }
  /* it follows until it is cancelled, as the real job does */
  for (let n = 0; request.follow; n++) {
    const r = record(n)
    yield {
      text: line(r),
      value: r,
    }
  }
  yield* stepsOf(['Reading the run logs'])
  const all = SAID.map((_, n) => record(n))
  const records = all.slice(Math.max(0, all.length - (request.limit ?? all.length)))
  return {
    value: {
      count_by: [],
      counts: [],
      groups: 0,
      matched: all.length,
      records,
      runs: [RUN],
      unreadable: [],
    },
    text: records.map(line).join('\n'),
    exit: 0,
  }
}

/* the jobs that only read, and those that change something */
export function readsOf(world: World): Scripts {
  return {
    doctor: (request) => doctor(world, request),
    game_find: gameFind,
    logs,
    verify: (request) => verify(world, request),
    ...profileReads(world),
    ...modReads(world),
    ...pluginReads(world),
    ...lodReads(world),
    ...ttwReads(world),
    ...raulReads(world),
  }
}
export function changesOf(world: World): Changes {
  return {
    ...profileChanges(world),
    ...modChanges(world),
    ...pluginChanges(world),
    ...lodChanges(world),
    ...ttwChanges(world),
    ...raulChanges(world),
  }
}
