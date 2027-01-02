// SPDX-License-Identifier: GPL-3.0-only
/* The made-up runs about the add-ons of Raul and the tools that it fetches: one add-on, for a plugin of the demo, and four tools that
   each stand somewhere else. */
import type { AddonsListOutcomeAddonState, ToolsListOutcomeTool } from '../jobs.gen'
import type { Changes, Scripts } from './script'
import type { Instance, Profile, World } from './world'
import { refused } from './script'
import { instanceOf, isRefusal, keyOf, onInstance, profileOf } from './world'

const ADDON = {
  id: 'porch-lamp-glow',
  name: 'Demo Porch Lamps',
  plugin: 'Demo Porch Lamps.esp',
  trigger: 'Better Doors.esp',
  version: 2,
  summary: 'A softer light on the lamps beside the doors.',
}
const TOOLS: ToolsListOutcomeTool[] = [
  {
    name: 'demo-sorter',
    version: '0.26.1',
    state: 'linked',
    detail: 'part of Raul, from the tag 0.26.1',
  },
  {
    name: 'demo-masterlist',
    version: '2026.11',
    state: 'not-fetched',
    detail: '`raul tools fetch demo-masterlist` downloads it',
  },
  {
    name: 'demo-packer',
    version: '1.2.0',
    state: 'needs-trust',
    detail: 'no pinned checksum; `raul tools trust demo-packer 1.2.0` confirms one',
  },
  {
    name: 'demo-reader',
    version: '3.0',
    state: 'no-asset',
    detail: 'no file for this system',
  },
]

/* where the add-on stands: one that was there once and is off or gone now was the player's choice */
function stateOf(world: World, at: Instance, lists: Profile): AddonsListOutcomeAddonState {
  const active = lists.plugins.some((one) => one.name === ADDON.trigger && one.on)
  const entry = lists.mods.find((one) => one.name === ADDON.name)
  const status = entry?.on
    ? 'up_to_date'
    : entry || world.given.includes(keyOf(at, lists))
      ? 'turned_off'
      : active
        ? 'out_of_date'
        : 'not_needed'
  return {
    id: ADDON.id,
    name: ADDON.name,
    plugin: ADDON.plugin,
    trigger_plugin: ADDON.trigger,
    version: ADDON.version,
    summary: ADDON.summary,
    enabled: entry?.on ?? null,
    error: null,
    changes: [],
    status,
  }
}
function reportOf(at: Instance, lists: Profile, addon: AddonsListOutcomeAddonState, dry_run: boolean): {
  addons: AddonsListOutcomeAddonState[]
  contract: 'raul-addons'
  dry_run: boolean
  instance: string
  profile: string
  schema_version: 1
} {
  return {
    addons: [addon],
    contract: 'raul-addons',
    dry_run,
    instance: at.name,
    profile: lists.name,
    schema_version: 1,
  }
}
function toolsOf(world: World): ToolsListOutcomeTool[] {
  return TOOLS.map((one) => world.fetched.includes(one.name)
    ? { ...one, state: 'verified', detail: 'SHA-256 made up for this demo' }
    : one)
}

export function toolReads(world: World): Scripts {
  return {
    * addons_list(request) {
      const at = instanceOf(world, request)
      if (isRefusal(at)) return at
      const lists = profileOf(at, request)
      if (isRefusal(lists)) return lists
      const addon = stateOf(world, at, lists)
      return {
        value: reportOf(at, lists, addon, true),
        text: `the add-ons of the Profile \`${lists.name}\`\n  \`${addon.name}\`: ${addon.status}`,
        exit: 0,
      }
    },
    * tools_list() {
      const tools = toolsOf(world)
      return {
        value: { tools },
        text: tools.map((one) => `${one.name} ${one.version}: ${one.state} (${one.detail})`).join('\n'),
        exit: 0,
      }
    },
  }
}

export function toolChanges(world: World): Changes {
  return {
    addons_apply: (request) => {
      return onInstance(world, (at) => {
        const lists = profileOf(at, request)
        if (isRefusal(lists)) return lists
        if (stateOf(world, at, lists).status !== 'out_of_date') return []
        at.installed[ADDON.name] = {
          files: [ADDON.plugin],
          plugin: ADDON.plugin,
          needs: [ADDON.trigger],
          categories: [],
          generated: true,
        }
        lists.mods.unshift({ name: ADDON.name, on: true })
        lists.plugins.push({ name: ADDON.plugin, on: true })
        return [`bring \`${ADDON.name}\` up to date with \`${ADDON.trigger}\` in the Profile \`${lists.name}\``]
      }, (at, changes) => {
        const lists = profileOf(at, request)
        if (isRefusal(lists)) throw new Error('the Profile was there a moment ago')
        if (changes.length) world.given.push(keyOf(at, lists))
        return reportOf(at, lists, {
          ...stateOf(world, at, lists),
          ...(changes.length && { status: 'added' }),
          changes,
        }, false)
      }, { undo: false })(request)
    },
    tools_fetch: (request) => {
      const one = toolsOf(world).find((tool) => tool.name === request.tool)
      if (!one) return refused(`the lock file has no tool \`${request.tool}\``)
      if (one.state === 'needs-trust') {
        return refused(`\`${one.name}\` has no pinned checksum. Compare it yourself with \`raul tools trust ${one.name} ${one.version}\``)
      }
      const path = `/home/demo/raul/tools/${one.name}`
      return {
        changes: one.state === 'verified'
          ? []
          : [`download ${one.name} ${one.version} from https://example.org/${one.name}`],
        steps: ['Downloading it', 'Comparing it with its checksum'],
        make: () => {
          world.fetched.push(one.name)
          return {
            value: {
              tool: one.name,
              version: one.version,
              fetched: true,
              path,
              sha256: 'made up for this demo',
              checks: ['its checksum is the one of the lock file'],
            },
            text: `downloaded: ${one.name} ${one.version} is at ${path}`,
          }
        },
      }
    },
  }
}
