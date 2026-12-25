// SPDX-License-Identifier: GPL-3.0-only
/* The made-up runs about the Load order: the plugins with what they need, sorting by made-up rules, and the rules themselves. */
import type { PluginsListOutcomePluginRow, SortCheckOutcomeRulesSay, SortRulesStatusOutcome } from '../jobs.gen'
import type { Changes, Scripts } from './script'
import type { Instance, PluginEntry, Profile, World } from './world'
import { refused } from './script'
import { BASE, instanceOf, isRefusal, notStaged, onInstance, onProfile, profileOf } from './world'

type Refusal = ReturnType<typeof refused>
/* the made-up rules: what loads after what, in the order that a sort wants. A master is always first. */
const ORDER = [
  'Lantern Core.esm',
  'Paper Maps.esp',
  'Quiet Hills.esp',
  'Rainy Season.esp',
  'Better Doors.esp',
  'Lantern Patch.esp',
]
const SAYS: Record<string, string> = { 'Better Doors.esp': 'Clean it **once**, then sort again.' }
const LIST = '/home/demo/raul/masterlist.yaml'

const rank = (name: string): number => ORDER.indexOf(name)
/* the Mod that has a plugin, and the plugins that it needs */
function modOf(at: Instance, lists: Profile, plugin: string): { mod: string; needs: string[] } | null {
  const mod = lists.mods.find((one) => one.on && at.installed[one.name]?.plugin === plugin)?.name
  return mod === undefined
    ? null
    : { mod, needs: at.installed[mod]?.needs ?? [] }
}
/* the order as the rules want it, with the locked plugins where they are kept */
function sorted(plugins: PluginEntry[]): PluginEntry[] {
  const free = plugins.filter((one) => one.name !== BASE && !one.locked).sort((a, b) => rank(a.name) - rank(b.name))
  const next = [
    ...plugins.filter((one) => one.name === BASE),
    ...free,
  ]
  for (const one of plugins.filter((it) => it.locked).sort((a, b) => (a.locked ?? 0) - (b.locked ?? 0))) next.splice((one.locked ?? 1) - 1, 0, one)
  return next
}
interface Move { plugin: string; from: number; to: number; why: string | null }
function movesOf(found: PluginEntry[], next: PluginEntry[]): Move[] {
  return next.flatMap((one, i) => {
    const from = found.indexOf(one)
    const before = next[i - 1]?.name
    return from === i
      ? []
      : [
          {
            plugin: one.name,
            from: from + 1,
            to: i + 1,
            why: before === undefined
              ? null
              : `to load after ${before} (masterlist)`,
          },
        ]
  })
}
function saysOf(at: Instance, lists: Profile): SortCheckOutcomeRulesSay {
  const moved = new Map(movesOf(lists.plugins, sorted(lists.plugins)).map((one) => [one.plugin, one]))
  const plugins = lists.plugins.map(({ name }) => {
    const missing = (modOf(at, lists, name)?.needs ?? []).filter((need) => !lists.plugins.some((one) => one.name === need))
    const move = moved.get(name)
    return {
      plugin: name,
      links: [],
      tags_added: [],
      tags_in_description: [],
      tags_removed: [],
      says: [
        ...missing.map((need) => ({ kind: 'problem', text: `needs ${need}, which is not in the Load order` })),
        ...(move?.why
          ? [
              { kind: 'problem', text: `has ${move.why.replace(/ \(.*/, '')}` },
            ]
          : []),
        ...(SAYS[name]
          ? [
              { kind: 'say', text: SAYS[name] },
            ]
          : []),
      ],
    }
  }).filter((one) => one.says.length)
  return {
    from: {
      digest: '0'.repeat(40),
      updated: null,
      version: '0.1-demo',
    },
    general: [],
    not_installed: [],
    plugins,
    problems: plugins.flatMap((one) => one.says).filter((one) => one.kind === 'problem').length,
    warnings: [],
  }
}
function rulesOf(world: World): SortRulesStatusOutcome {
  return {
    bash_tags: world.rules
      ? [
          'Delev',
          'Names',
        ]
      : [],
    messages: world.rules
      ? 412
      : 0,
    new_messages: 0,
    pinned: '0.1-demo',
    stored: world.rules,
    updated_days_ago: world.rules
      ? 0
      : null,
    version: world.rules
      ? '0.1-demo'
      : null,
  }
}

export function pluginReads(world: World): Scripts {
  return {
    * plugins_list(request) {
      const at = instanceOf(world, request)
      if (isRefusal(at)) return at
      const lists = profileOf(at, request)
      if (isRefusal(lists)) return lists
      const plugins = lists.plugins.map((one, i): PluginsListOutcomePluginRow => {
        const from = modOf(at, lists, one.name)
        const masters = (from?.needs ?? []).map((name) => {
          const there = lists.plugins.find((other) => other.name === name)
          return { name, active: !!there?.on, present: !!there }
        })
        return {
          name: one.name,
          position: i + 1,
          active: one.on,
          forced: one.name === BASE,
          installed: true,
          locked: one.locked ?? null,
          header_error: null,
          masters,
          masters_missing: masters.filter((master) => !master.present).length,
          provider: from?.mod ?? 'the base copy',
        }
      })
      return {
        value: {
          profile: lists.name,
          schema_version: 1,
          plugins,
          locks: plugins.flatMap((one) => one.locked
            ? [
                { name: one.name, position: one.locked, listed: true },
              ]
            : []),
        },
        text: plugins.map((one) => `${one.active
          ? '*'
          : ' '} ${one.name}`).join('\n'),
        exit: 0,
      }
    },
    * sort_rules_status() {
      const value = rulesOf(world)
      return { value, text: `the masterlist ${value.pinned} is ${value.stored
        ? ''
        : 'not '}on this machine`, exit: 0 }
    },
    * sort_check(request) {
      yield { label: 'Reading the plugins', done: 0, total: 1 }
      const at = instanceOf(world, request)
      if (isRefusal(at)) return at
      const lists = profileOf(at, request)
      if (isRefusal(lists)) return lists
      const no = notStaged(at, lists)
      if (no) return no
      const says = saysOf(at, lists)
      return {
        value: { masterlist: LIST, says },
        text: `${says.problems} rules are broken`,
        exit: says.problems
          ? 1
          : 0,
      }
    },
  }
}

/* finds the plugin of a request, which is not one that always loads first */
function pluginOf(lists: Profile, name: string): PluginEntry | Refusal {
  const one = lists.plugins.find((it) => it.name.toLowerCase() === name.toLowerCase())
  if (!one) return refused(`\`${name}\` is not in the Load order of this profile`)
  return one.name === BASE
    ? refused(`\`${BASE}\` is always first and does not move`)
    : one
}
export function pluginChanges(world: World): Changes {
  return {
    plugins_enable: onProfile(world, (lists, request, at) => {
      const turned: string[] = []
      for (const name of request.plugins) {
        const one = pluginOf(lists, name)
        if (isRefusal(one)) return one
        for (const need of modOf(at, lists, one.name)?.needs ?? []) {
          const master = lists.plugins.find((it) => it.name === need)
          if (!master?.on && !(master && request.with_masters)) return refused(`\`${one.name}\` needs \`${need}\`, which is not active`)
          if (!master.on) turned.push(need)
          master.on = true
        }
        if (!one.on) turned.push(one.name)
        one.on = true
      }
      return turned.length
        ? [`make active in the Profile \`${lists.name}\`: ${turned.join(', ')}`]
        : []
    }),
    plugins_disable: onProfile(world, (lists, request) => {
      const turned: string[] = []
      for (const name of request.plugins) {
        const one = pluginOf(lists, name)
        if (isRefusal(one)) return one
        if (one.on) turned.push(one.name)
        one.on = false
      }
      return turned.length
        ? [`make inactive in the Profile \`${lists.name}\`: ${turned.join(', ')}`]
        : []
    }),
    plugins_move: onProfile(world, (lists, request, at) => {
      const one = pluginOf(lists, request.name)
      if (isRefusal(one)) return one
      const rest = lists.plugins.filter((it) => it !== one)
      const beside = rest.findIndex((it) => it.name === (request.before ?? request.after))
      const to = request.top
        ? 1
        : request.bottom
          ? rest.length
          : beside + (request.after
            ? 1
            : 0)
      const next = [
        ...rest.slice(0, to),
        one,
        ...rest.slice(to),
      ]
      const later = (modOf(at, lists, one.name)?.needs ?? []).find((need) => next.findIndex((it) => it.name === need) > to)
      if (later || to < 1) return refused(`\`${one.name}\` cannot load before \`${later ?? BASE}\``)
      if (next.every((it, i) => it === lists.plugins[i])) return []
      lists.plugins = next
      return [`change the place in the Load order of the Profile \`${lists.name}\` of: ${one.name}`]
    }),
    plugins_lock: onProfile(world, (lists, request) => {
      const one = pluginOf(lists, request.name)
      if (isRefusal(one)) return one
      if (one.locked === request.position) return []
      one.locked = request.position
      const rest = lists.plugins.filter((it) => it !== one)
      lists.plugins = [
        ...rest.slice(0, request.position - 1),
        one,
        ...rest.slice(request.position - 1),
      ]
      return [`keep in the Load order of the Profile \`${lists.name}\`: ${one.name} at position ${request.position}`]
    }),
    plugins_unlock: onProfile(world, (lists, request) => {
      const one = pluginOf(lists, request.name)
      if (isRefusal(one)) return one
      if (!one.locked) return []
      delete one.locked
      return [`no longer keep at its position in the Load order of the Profile \`${lists.name}\`: ${one.name}`]
    }),
    sort: (request) => {
      let moved: Move[] = []
      const change = onInstance(world, (at) => {
        const lists = profileOf(at, request)
        if (isRefusal(lists)) return lists
        const no = notStaged(at, lists)
        if (no) return no
        const next = sorted(lists.plugins)
        moved = movesOf(lists.plugins, next)
        lists.plugins = next
        return moved.length
          ? [
              ...moved.map((one) => `move ${one.plugin} from ${one.from} to ${one.to}, ${one.why}`),
              `write plugins.txt and loadorder.txt of the Profile \`${lists.name}\``,
            ]
          : []
      }, (at, changes, undo) => {
        const lists = profileOf(at, request)
        const plugins = isRefusal(lists)
          ? []
          : lists.plugins
        return {
          profile: request.profile ?? at.selected ?? '',
          masterlist: LIST,
          moved,
          order: plugins.map((one) => ({ plugin: one.name, active: one.on })),
          lists_written: changes.length > 0,
          times_set: moved.length,
          undo,
          says: null,
        }
      }, {
        looks: ['Reading the plugins', 'Sorting them'],
      })
      return change(request)
    },
    profile_stage: (request) => {
      let files = 0
      return onInstance(world, (at) => {
        const lists = profileOf(at, request)
        if (isRefusal(lists)) return lists
        files = 12 + lists.mods.filter((one) => one.on).flatMap((one) => at.installed[one.name]?.files ?? []).length
        const changes = lists.unstaged
          ? [`build the Staging tree of the Profile \`${lists.name}\` with ${files} files`]
          : []
        delete lists.unstaged
        return changes
      }, (at) => ({
        profile: request.profile ?? at.selected ?? '',
        tree: `${at.folder}/staging/${request.profile ?? at.selected ?? ''}/data`,
        files,
        linked: files,
        copied: 0,
        overridden: 0,
        mode: 'full',
        operations: files,
        report: null,
      }), {
        undo: false,
        steps: ['Linking the files'],
      })(request)
    },
    sort_rules_update: () => ({
      changes: world.rules
        ? []
        : ['fetch the masterlist 0.1-demo and keep it'],
      steps: ['Fetching the masterlist'],
      make: () => {
        world.rules = true
        return {
          value: rulesOf(world),
          text: 'the masterlist 0.1-demo is here; it holds 412 messages',
        }
      },
    }),
  }
}
