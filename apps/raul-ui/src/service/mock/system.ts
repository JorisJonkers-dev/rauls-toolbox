// SPDX-License-Identifier: GPL-3.0-only
/* The made-up runs about the engine, Raul's own updates, the run logs and the bug report. */
import type { LogsOutcomeLogRecord, ReportBundleOutcomeBundleItem } from '../jobs.gen'
import type { OutcomeOf, RequestOf } from '../types'
import type { Change, Changes, End, Scripts, Step } from './script'
import type { World } from './world'
import { failed, refused, stepsOf } from './script'
import { instanceOf, isRefusal } from './world'

const NEWEST = '1.3.0'
const NOTES = ['Rain falls in towns too', 'A save is written in half the time']
const RELEASE = '0.5.0'

const RUNS = ['demo-run-1', 'demo-run-2'] as const
const SAID: [LogsOutcomeLogRecord['level'], string, string, string | null][] = [
  [
    'info',
    'play',
    'the game started',
    null,
  ],
  [
    'info',
    'play',
    'a mod was loaded',
    'Lantern Patch',
  ],
  [
    'warn',
    'play',
    'a texture is larger than it needs to be',
    'Better Doors',
  ],
  [
    'info',
    'play',
    'a save was written',
    null,
  ],
  [
    'error',
    'play',
    'a script stopped',
    'Lantern Patch',
  ],
]
function record(n: number, run: string = RUNS[1]): LogsOutcomeLogRecord {
  const [level, op, msg, mod] = SAID[n % SAID.length] ?? [
    'info',
    'play',
    'nothing happened',
    null,
  ]
  return {
    ts: new Date(Date.UTC(2026, 0, run === RUNS[1]
      ? 2
      : 1, 12, 0, n)).toISOString(),
    level,
    op,
    msg,
    mod,
    run_id: run,
    seq: n,
  }
}
function line(r: LogsOutcomeLogRecord): string {
  return `${r.ts} ${r.level.padEnd(5)} ${r.msg}${r.mod
    ? ` mod=${r.mod}`
    : ''}`
}
/* The demo knows the filters that the page System writes and no other: how bad at least, and a text that is anywhere. */
const FILTER = /^(?:level >= (warn|error))?(?: and )?(?:\(msg ~ "\(\?i\)((?:[^"\\]|\\.)*)" or .*\))?$/
function wanted(filter: string): ((r: LogsOutcomeLogRecord) => boolean) | null {
  const found = FILTER.exec(filter)
  if (!found) return null
  const [, least, pattern] = found
  const text = new RegExp((pattern ?? '').replace(/\\(["\\])/g, '$1'), 'i')
  return (r) => (r.level === 'error' || least !== 'error') && (r.level !== 'info' || !least) && text.test(`${r.op} ${r.msg} ${r.mod}`)
}
function* logs(request: RequestOf<'logs'>): Generator<Step, End<OutcomeOf<'logs'>>, void> {
  if (request.count_by?.length) return refused('this demo shows made-up records and cannot count them')
  const fits = wanted(request.filter ?? '')
  if (!fits) return refused('this demo knows no such filter; the program itself does')
  if (request.follow && request.filter) return refused('this demo follows every record, without a filter')
  const run = request.run ?? 'last'
  const runs = run === 'all'
    ? [...RUNS]
    : run === 'last'
      ? [RUNS[1]]
      : RUNS.filter((one) => one.startsWith(run))
  if (!runs.length) return failed(`there is no run \`${run}\`; this demo has ${RUNS.join(' and ')}`)
  /* it follows until it is cancelled, as the real job does */
  for (let n = 0; request.follow; n++) {
    const r = record(n)
    yield {
      text: line(r),
      value: r,
    }
  }
  yield* stepsOf(['Reading the run logs'])
  /* the records are from long ago, so a time limit leaves none */
  const all = request.since
    ? []
    : runs.flatMap((one) => SAID.map((_, n) => record(n, one))).filter(fits)
  const records = all.slice(Math.max(0, all.length - (request.limit ?? all.length)))
  return {
    value: {
      count_by: [],
      counts: [],
      groups: 0,
      matched: all.length,
      records,
      runs,
      unreadable: [],
    },
    text: records.map(line).join('\n') || 'no record matches',
    exit: 0,
  }
}

function versionsOf({ raul: { engines, channel } }: World, check: boolean): NonNullable<OutcomeOf<'engine_status'>['nv_rs']> {
  return {
    ...engines,
    channel,
    offered: check && channel === 'rolling'
      ? { version: NEWEST, build: 'release', notes: NOTES }
      : null,
  }
}
export function systemReads(world: World): Scripts {
  return {
    logs,
    * engine_status(request) {
      const at = instanceOf(world, request)
      if (isRefusal(at)) return at
      if (request.check) yield* stepsOf(['Reading the releases'])
      const { engines, channel } = world.raul
      return {
        value: {
          instance: at.name,
          engine: at.engine,
          engines: ([
            { engine: 'nv-rs', ready: true, version: engines.active },
            {
              engine: 'original',
              ready: true,
              version: '1.4.0.525',
              plugin_limit: 130,
            },
            {
              engine: 'nvengine',
              ready: false,
              note: 'it is not installed; `raul engine install nvengine` downloads it',
            },
          ] as const).map((one) => ({ ...one, chosen: one.engine === at.engine })),
          nv_rs: versionsOf(world, !!request.check),
          nv_rs_note: request.check && channel === 'stable'
            ? 'no engine is offered on the stable channel: no engine build has been tested and listed yet. The rolling channel offers the newest build'
            : null,
          plugins: at.profiles.find((one) => one.name === at.selected)?.plugins.filter((one) => one.on).length ?? null,
        },
        text: `the Instance \`${at.name}\` is played with \`${at.engine}\``,
        exit: 0,
      }
    },
    * update_status() {
      const { atStart, ready, version, previous } = world.raul
      return {
        value: {
          current: version,
          check_at_start: atStart,
          updatable: true,
          ready,
          previous,
        },
        text: `raul ${version}`,
        exit: 0,
      }
    },
    * update_check() {
      yield* stepsOf(['Reading the releases'])
      const { version } = world.raul
      return {
        value: {
          current: version,
          compared: true,
          newer: version === RELEASE
            ? []
            : [
                {
                  version: RELEASE,
                  published: '2026-01-02',
                  url: 'https://example.org/raul/0.5.0',
                  notes: [
                    {
                      part: 'Mods',
                      lines: ['An install can be stopped and gone on with'],
                    },
                    {
                      part: 'Distant land',
                      lines: ['A build uses all the processors'],
                    },
                  ],
                },
              ],
        },
        text: version === RELEASE
          ? `raul ${version} is the newest release`
          : `raul ${RELEASE} is out; you have ${version}. Get it with \`raul update download\``,
        exit: 0,
      }
    },
    * report_bug() {
      return {
        value: {
          address: 'https://example.org/raul/report',
          steps: [
            'write down what you did, what happened and what you expected',
            'run `raul report bundle` for a file with the versions, the lists of an Instance and the last logs; with --hide-names it has no names of mods',
            'look through that file, and leave out what you do not want to share',
            'open the address below in a browser and fill in the form; add the file there if you want to',
          ],
          system: 'demo x86_64',
          version: world.raul.version,
        },
        text: 'open the form and fill it in',
        exit: 0,
      }
    },
  }
}

const ITEMS: ReportBundleOutcomeBundleItem[] = [
  { name: 'versions.json', bytes: 112, what: 'the version of Raul, the system and the processor' },
  { name: 'config.json', bytes: 491, what: 'the settings of Raul and the folders of the Instances' },
  { name: 'mods.json', bytes: 902, what: 'the mods of the Profile' },
  { name: 'plugins.json', bytes: 540, what: 'the plugins in Load order' },
  { name: 'doctor.json', bytes: 2513, what: 'what the Doctor found' },
  { name: 'logs/demo-run-2.ndjson', bytes: 398, what: 'a run log, the end of a long one' },
]
const GET = [
  'Reading the releases',
  'Downloading',
  'Downloading',
  'Checking the download',
]

export function systemChanges(world: World): Changes {
  const { raul } = world
  /* the Instances that are played with nv-rs */
  const players = (): string[] => world.instances.filter((one) => one.engine === 'nv-rs').map((one) => one.name)
  /* runs another version of Raul itself */
  const move = (to: string, previous: string | null, changes: string[]): Change<{ from: string; to: string }> => ({
    changes,
    make: () => {
      const from = raul.version
      Object.assign(raul, { version: to, previous, ready: null })
      return {
        value: { from, to },
        text: `version ${to} is installed in the place of ${from}. The next start of raul uses it`,
      }
    },
  })
  return {
    engine_use: (request) => {
      const at = instanceOf(world, request)
      if (isRefusal(at)) return at
      const before = at.engine
      const { engine } = request
      return {
        changes: before === engine
          ? []
          : [
              `play the Instance \`${at.name}\` with \`${engine}\` instead of \`${before}\``,
              ...engine === 'nvengine'
                ? ['`nvengine` is not ready: it is not installed; `raul engine install nvengine` downloads it']
                : [],
            ],
        make: () => {
          at.engine = engine
          return {
            value: { before, engine, instance: at.name },
            text: `the Instance \`${at.name}\` is played with \`${engine}\` now`,
          }
        },
      }
    },
    engine_update: (request) => {
      const at = instanceOf(world, request)
      if (isRefusal(at)) return at
      const { engines, channel } = raul
      if (channel === 'stable') return refused('no engine is offered on the stable channel: no engine build has been tested and listed yet. Nothing was downloaded')
      const before = engines.active
      return {
        changes: before === NEWEST
          ? []
          : [
              `download nv-rs ${NEWEST}, check it against its checksum, and let it check the Instance \`${at.name}\``,
              `run nv-rs ${NEWEST} in the place of ${before}, which is kept to roll back to`,
              players().length
                ? `these Instances are played with it from the next start: ${players().join(', ')}`
                : 'no Instance is played with nv-rs; `raul engine use nv-rs` chooses it',
            ],
        steps: GET,
        make: () => {
          const downloaded = !engines.installed.includes(NEWEST)
          if (downloaded) engines.installed.unshift(NEWEST)
          if (before !== NEWEST) Object.assign(engines, { active: NEWEST, previous: before })
          return {
            value: {
              version: NEWEST,
              before,
              downloaded,
              players: players(),
            },
            text: `nv-rs ${NEWEST} is the one that runs now`,
          }
        },
      }
    },
    engine_rollback: () => {
      const { engines } = raul
      const { previous, active } = engines
      if (!previous) return refused('there is no earlier engine to roll back to')
      return {
        changes: [`run nv-rs ${previous} in the place of ${active}, which is kept to roll back to`],
        make: () => {
          Object.assign(engines, { active: previous, previous: active })
          return {
            value: {
              from: active,
              to: previous,
              players: players(),
            },
            text: `nv-rs ${previous} is the one that runs now`,
          }
        },
      }
    },
    engine_remove: ({ release }) => {
      const { engines } = raul
      if (!engines.installed.includes(release)) return refused(`nv-rs ${release} is not on this machine (there are: ${engines.installed.join(', ')})`)
      if (release === engines.active || release === engines.previous) return refused(`nv-rs ${release} is kept: it runs, or it is the one that a rollback returns to`)
      return {
        changes: [`delete nv-rs ${release} from this machine`],
        make: () => {
          engines.installed = engines.installed.filter((one) => one !== release)
          return {
            value: { installed: engines.installed, version: release },
            text: `nv-rs ${release} is deleted`,
          }
        },
      }
    },
    update_download: () => ({
      changes: raul.version === RELEASE || raul.ready
        ? []
        : [`download release v${RELEASE}, check it and keep it ready to install. Version ${raul.version} stays in place`],
      steps: GET,
      make: () => {
        raul.ready = RELEASE
        return {
          value: { current: raul.version, ready: RELEASE },
          text: `version ${RELEASE} is downloaded and checked. \`raul update install\` installs it`,
        }
      },
    }),
    update_install: () => raul.ready
      ? move(raul.ready, raul.version, [
          `install version ${raul.ready} in the place of ${raul.version}, which is kept to roll back to`,
          'start the new version once to see that it works, and roll back when it does not',
        ])
      : refused('no update is downloaded, so there is nothing to install'),
    update_rollback: () => raul.previous
      ? move(raul.previous, null, [`restore version ${raul.previous} in place of ${raul.version}`])
      : refused('there is no earlier version to roll back to'),
    report_bundle: (request) => {
      const at = instanceOf(world, request)
      if (isRefusal(at)) return at
      const file = request.out ?? 'raul-report.zip'
      if (world.written.includes(file)) return refused(`${file} is there already, and it is not replaced: give another name`)
      return {
        changes: [
          `write ${file} with`,
          ...ITEMS.map((one) => `${one.name}  ${one.bytes} bytes  ${one.what}`),
          ...request.hide_names
            ? ['a word stands in for the name of every mod and plugin']
            : [],
        ],
        make: () => {
          world.written.push(file)
          return {
            value: { file, hide_names: !!request.hide_names, items: ITEMS },
            text: `wrote ${file}`,
          }
        },
      }
    },
  }
}
