// SPDX-License-Identifier: GPL-3.0-only
/* The made-up runs about LOD: the settings of a Profile, a build that becomes a Mod, and the check of what it made. */
import type { LodGenerateOutcome, LodSettingsShowOutcome, LodSettingsShowOutcomeOptionState } from '../jobs.gen'
import type { Change, Changes, Scripts } from './script'
import type { Of, Profile, World } from './world'
import { refused } from './script'
import { instanceOf, isRefusal, notStaged, onInstance, profileOf } from './world'

type Refusal = ReturnType<typeof refused>
type Kind = LodSettingsShowOutcomeOptionState['kind']
/* some of the options that the generator has, with their tier, kind, default and limits */
const OPTIONS: [key: string, tier: number, kind: Kind, value: unknown, min?: number, max?: number][] = [
  ['worlds', 1, 'names', []],
  ['output.terrain', 1, 'switch', true],
  ['output.water', 1, 'switch', true],
  ['output.objects', 1, 'switch', true],
  ['output.trees', 1, 'switch', true],
  ['trees.density', 2, 'number', 1, 0, 1],
  [
    'threads',
    1,
    'count',
    null,
    1,
    4_294_967_295,
  ],
  ['memory_cap_mib', 1, 'count', null, 1],
  ['memory_mib', 2, 'count', null, 1],
  [
    'terrain.drop_unseen',
    3,
    'number',
    null,
    512,
    100_000,
  ],
  [
    'terrain.exclude_plugins',
    3,
    'names',
    [],
  ],
  ['terrain.only_plugins', 3, 'names', []],
  ['objects.far_glow', 3, 'switch', true],
  ['output.pack', 3, 'switch', true],
]
/* the memory that the made-up build needs, in MiB */
const NEEDS = 5120
const WHEN = 1_800_000_000
const MANY = [
  ['terrain', 312],
  ['objects', 188],
  ['trees', 96],
] as const

const nameOf = (lists: Profile): string => `Generated LOD (${lists.name})`
function madeFrom(lists: Profile): string {
  return JSON.stringify([
    lists.plugins.filter((one) => one.on).map((one) => one.name),
    lists.lod.set,
  ])
}
const valueOf = (lists: Profile, key: string): unknown => lists.lod.set[key] ?? OPTIONS.find((one) => one[0] === key)?.[3]
function shownSettings(world: World, of: Of): LodSettingsShowOutcome | Refusal {
  const at = instanceOf(world, of)
  if (isRefusal(at)) return at
  const lists = profileOf(at, of)
  if (isRefusal(lists)) return lists
  const { set, before } = lists.lod
  return {
    contract: 'raul-lod-settings',
    schema_version: 1,
    instance: at.name,
    profile: lists.name,
    exists: Object.keys(set).length > 0,
    file: `${at.folder}/profiles/${lists.name}/raul-lod.toml`,
    restore_point: before && 'raul-lod.toml.previous',
    warnings: [],
    options: OPTIONS.map(([key, tier, kind, value, min, max]) => ({
      key,
      tier,
      kind,
      default: value,
      value: valueOf(lists, key),
      min: min ?? null,
      max: max ?? null,
      overridden: key in set,
      restores: true,
    })),
  }
}
/* the words of a request as the value of an option */
function parsed(key: string, words: string[]): { value: unknown } | Refusal {
  const option = OPTIONS.find((one) => one[0] === key)
  if (!option) return refused(`there is no LOD setting \`${key}\``)
  const [, , kind, , min = -Infinity, max = Infinity] = option
  const [word = ''] = words
  if (kind === 'switch') return { value: word === 'true' }
  if (kind !== 'number' && kind !== 'count') return { value: words }
  const n = Number(word)
  return word === '' || !(n >= min && n <= max)
    ? refused(`\`${key}\` takes a number from ${min} to ${max}, not \`${word}\``)
    : { value: n }
}

/* a change to the settings of a Profile: `edit` gives the settings after it */
function setting<R extends Of>(world: World, edit: (lists: Profile, request: R) => Record<string, unknown> | Refusal): (request: R) => Change<LodSettingsShowOutcome> | Refusal {
  return (request) => {
    const change = onInstance<R, null>(world, (at) => {
      const lists = profileOf(at, request)
      if (isRefusal(lists)) return lists
      const next = edit(lists, request)
      if (isRefusal(next)) return next
      const lines = OPTIONS.flatMap(([key, , , value]) => JSON.stringify(next[key]) === JSON.stringify(lists.lod.set[key])
        ? []
        : [`change ${key} from ${JSON.stringify(valueOf(lists, key))} to ${JSON.stringify(next[key] ?? value)}`])
      lists.lod = { ...lists.lod, set: next, before: lists.lod.set }
      return lines
    }, () => null, { undo: false })(request)
    return isRefusal(change)
      ? change
      : {
          changes: change.changes,
          make: () => {
            const { text } = change.make()
            const value = shownSettings(world, request)
            if (isRefusal(value)) throw new Error(value.failure.summary)
            return { value, text }
          },
        }
  }
}

export function lodReads(world: World): Scripts {
  const listsOf = (of: Of): Profile | Refusal => {
    const at = instanceOf(world, of)
    return isRefusal(at)
      ? at
      : profileOf(at, of)
  }
  const unstaged = (of: Of, lists: Profile): Refusal | null => {
    const at = instanceOf(world, of)
    return isRefusal(at)
      ? at
      : notStaged(at, lists)
  }
  return {
    * lod_settings_show(request) {
      const value = shownSettings(world, request)
      return isRefusal(value)
        ? value
        : {
            value,
            text: value.options.map((one) => `${one.key} = ${JSON.stringify(one.value)}`).join('\n'),
            exit: 0,
          }
    },
    * lod_estimate(request) {
      const lists = listsOf(request)
      if (isRefusal(lists)) return lists
      const no = unstaged(request, lists)
      if (no) return no
      const estimate = {
        basis: 'first_estimate' as const,
        covers: ['all'],
        expected_seconds: 420,
        output_bytes: 640_000_000,
        threads: 8,
        worlds: ['DemoWorld'],
      }
      return {
        value: { profile: lists.name, estimate },
        text: 'about 7 minutes and 640 MB',
        exit: 0,
      }
    },
    * lod_mods(request) {
      const lists = listsOf(request)
      if (isRefusal(lists)) return lists
      const at = lists.mods.findIndex((one) => one.name === nameOf(lists))
      const old = lists.lod.built !== madeFrom(lists)
      return {
        value: {
          contract: 'raul-lod-mods',
          schema_version: 1,
          instance: request.instance ?? world.current,
          profile: lists.name,
          own_name: nameOf(lists),
          mods: at < 0
            ? []
            : [
                {
                  name: nameOf(lists),
                  own: true,
                  legacy: false,
                  enabled: !!lists.mods[at]?.on,
                  position: at + 1,
                  files: 596,
                  generated_at: WHEN,
                  stale: {
                    state: old
                      ? 'must'
                      : 'current',
                    reason: old
                      ? 'the plugins or the settings changed since'
                      : '',
                  },
                },
              ],
        },
        text: nameOf(lists),
        exit: 0,
      }
    },
    * lod_masters(request) {
      const lists = listsOf(request)
      if (isRefusal(lists)) return lists
      const no = unstaged(request, lists)
      if (no) return no
      const at = instanceOf(world, request)
      const there = new Set(lists.plugins.map((one) => one.name))
      const left_out = lists.mods.filter((one) => one.on && !isRefusal(at)).flatMap((one) => {
        const holds = isRefusal(at)
          ? undefined
          : at.installed[one.name]
        const needs = (holds?.needs ?? []).filter((need) => !there.has(need)).map((master) => ({ master, why: 'not_installed' }))
        return holds?.plugin && needs.length
          ? [
              { plugin: holds.plugin, needs },
            ]
          : []
      })
      return {
        value: { profile: lists.name, left_out },
        text: `${left_out.length} plugins are left out`,
        exit: 0,
      }
    },
    * lod_verify(request) {
      const lists = listsOf(request)
      if (isRefusal(lists)) return lists
      if (!lists.mods.some((one) => one.name === nameOf(lists))) return refused(`the Profile \`${lists.name}\` has no generated LOD`)
      for (const [i, [label]] of MANY.entries()) yield { label, done: i, total: MANY.length }
      return {
        value: {
          contract: 'lodwright-verify',
          schema_version: 1,
          ok: true,
          errors: [],
          settings: 1,
          textures: 240,
          terrain_blocks: MANY[0][1],
          object_blocks: MANY[1][1],
          tree_blocks: MANY[2][1],
        },
        text: 'no error was found',
        exit: 0,
      }
    },
  }
}

/* the refusal of a build that may not use the memory it needs, with the number that is enough */
function tooLittle(of: { instance: string; profile: string }, limit: number): Refusal {
  return refused(
    `this run needs ${NEEDS} MiB of memory, and its limit is ${limit} MiB; the Mod is as it was. Set the LOD setting \`memory_cap_mib\` to ${NEEDS}, which is enough, and generate again (error memory_limit)`,
    {
      job: 'lod_settings_set',
      request: {
        ...of,
        key: 'memory_cap_mib',
        value: [
          String(NEEDS),
        ],
      },
    },
  )
}

/* the world that the demo builds LOD for */
const WORLD = 'DemoWasteland'

export function lodChanges(world: World): Changes {
  return {
    lod_settings_set: setting(world, (lists, { key, value = [] }) => {
      const read = parsed(key, value)
      return isRefusal(read)
        ? read
        : { ...lists.lod.set, [key]: read.value }
    }),
    lod_settings_unset: setting(world, (lists, { key }) => Object.fromEntries(Object.entries(lists.lod.set).filter(([other]) => other !== key))),
    lod_settings_reset: setting(world, () => ({})),
    lod_settings_undo: setting(world, (lists) => lists.lod.before ?? refused('there is no change to take back')),
    lod_generate: (request) => {
      let made = ''
      let current = false
      let stops: Refusal | null = null
      const change = onInstance<typeof request, LodGenerateOutcome>(world, (at) => {
        const lists = profileOf(at, request)
        if (isRefusal(lists)) return lists
        const no = notStaged(at, lists)
        if (no) return no
        made = nameOf(lists)
        current = lists.lod.built === madeFrom(lists) && made in at.installed
        const limit = valueOf(lists, 'memory_cap_mib')
        if (typeof limit === 'number' && limit < NEEDS && !current) stops = tooLittle({ instance: at.name, profile: lists.name }, limit)
        const there = made in at.installed
        at.installed[made] = {
          files: [`${made}.bsa`],
          categories: [],
          generated: true,
        }
        if (!lists.mods.some((one) => one.name === made)) lists.mods.unshift({ name: made, on: true })
        lists.lod.built = madeFrom(lists)
        return [
          `build the LOD of every world with land from ${lists.plugins.filter((one) => one.on).length} plugins`,
          'about 7 minutes, and about 640 MB',
          there
            ? `put it in the place of the Mod \`${made}\``
            : `add it as the Mod \`${made}\`, above the other Mods`,
          ...(current
            ? ['the LOD looks up to date; when it is, nothing is written']
            : []),
        ]
      }, () => ({
        changed: !current,
        up_to_date: current,
        files: 596,
        mod_name: made,
        warnings: [],
        worlds: [],
        built: current
          ? []
          : [
              {
                world: WORLD,
                kind: 'terrain_mesh',
                files: 341,
                bytes: 214_000_000,
              },
              {
                world: WORLD,
                kind: 'object_lod',
                files: 254,
                bytes: 426_000_000,
              },
            ],
        steps: current
          ? []
          : [
              {
                step: 'memory',
                files: 0,
                bytes: 0,
                wall_ms: 1_200,
              },
              {
                step: 'terrain',
                files: 341,
                bytes: 214_000_000,
                wall_ms: 96_000,
              },
              {
                step: 'terrain.places',
                files: 0,
                bytes: 0,
                wall_ms: 4_000,
              },
              {
                step: 'objects',
                files: 254,
                bytes: 426_000_000,
                wall_ms: 311_000,
              },
              {
                step: 'pack',
                files: 1,
                bytes: 640_000_000,
                wall_ms: 14_000,
              },
            ],
      }), {
        undo: false,
        steps: [
          'lod.read_plugins',
          'lod.terrain',
          'lod.objects',
          'lod.trees',
          'lod.pack',
          'lod.add_mod',
        ],
      })(request)
      return isRefusal(change)
        ? change
        : { ...change, stops }
    },
  }
}
