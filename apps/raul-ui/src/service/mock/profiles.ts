// SPDX-License-Identifier: GPL-3.0-only
/* The made-up runs about Instances and their Profiles. */
import type { ProfileListOutcomeProfileRow } from '../jobs.gen'
import type { Changes, Scripts } from './script'
import type { Instance, World } from './world'
import { refused } from './script'
import { changing, emptyProfile, instanceOf, isRefusal, onInstance, profileNamed, profileOf } from './world'

const IN_NO_NAME = /[\\/:*?"<>|]/
/* why a Profile cannot get this name; null when it can */
function nameTaken(at: Instance, name: string): ReturnType<typeof refused> | null {
  if (!name.trim() || IN_NO_NAME.test(name)) return refused(`\`${name}\` cannot be the name of a Profile`)
  return at.profiles.some((one) => one.name.toLowerCase() === name.toLowerCase())
    ? refused(`there is a Profile \`${name}\` already; choose another name`)
    : null
}

function selected(name: string, what: string): ReturnType<typeof refused> {
  return refused(`\`${name}\` is the selected profile and cannot be ${what}; select another profile first`)
}

export function profileReads(world: World): Scripts {
  return {
    * config_list() {
      const instances = world.instances.map(({ name, folder }) => ({ name, folder, current: name === world.current }))
      return {
        value: {
          file: '/home/demo/raul/config.toml',
          instances,
          settings: [
            { key: 'game.newvegas', value: '/games/New Vegas' },
            { key: 'game.fallout3', value: null },
            { key: 'instance', value: world.current },
          ],
        },
        text: instances.map((one) => `${one.current
          ? '*'
          : ' '} ${one.name}  ${one.folder}`).join('\n'),
        exit: 0,
      }
    },
    /* no test has been run in this world */
    * profile_stable_show(request) {
      const at = instanceOf(world, request)
      const lists = isRefusal(at)
        ? at
        : profileOf(at, request)
      return isRefusal(lists)
        ? lists
        : {
            value: {
              profile: lists.name,
              recorded_at: null,
              same_setup: null,
              since: [],
              problem: null,
            },
            text: `\`${lists.name}\` was never recorded as stable`,
            exit: 0,
          }
    },
    * profile_list(request) {
      const at = instanceOf(world, request)
      if (isRefusal(at)) return at
      const profiles = at.profiles.map(({ name, mods, plugins }): ProfileListOutcomeProfileRow => ({
        name,
        selected: name === at.selected,
        archive_invalidation: true,
        local_saves: true,
        local_settings: true,
        mods_enabled: mods.filter((one) => one.on).length,
        mods_total: mods.filter((one) => !one.separator).length,
        plugins_active: plugins.filter((one) => one.on).length,
        plugins_total: plugins.length,
      }))
      return {
        value: { profiles, selected: at.selected },
        text: profiles.map((one) => `${one.selected
          ? '*'
          : ' '} ${one.name}`).join('\n'),
        exit: 0,
      }
    },
  }
}

export function profileChanges(world: World): Changes {
  return {
    config_set: ({ key, value }) => {
      if (key !== 'instance') return refused('this demo can change only the current Instance')
      const at = instanceOf(world, { instance: value })
      if (isRefusal(at)) return at
      const old = world.current
      return {
        changes: at.name === old
          ? []
          : [`change \`instance\` from \`${old}\` to \`${at.name}\``],
        make: () => {
          world.current = at.name
          return {
            value: { key, old, new: at.name },
            text: `instance is \`${at.name}\` now`,
          }
        },
      }
    },
    profile_select: (request) => {
      const at = instanceOf(world, request)
      if (isRefusal(at)) return at
      const chosen = profileNamed(at, request.name)
      if (isRefusal(chosen)) return chosen
      const previous = at.selected
      const changed = previous !== chosen.name
      return {
        changes: changed
          ? [`make \`${chosen.name}\` the active Profile of the Instance \`${at.name}\` (now: ${previous ?? 'none'})`]
          : [],
        make: () => {
          at.selected = chosen.name
          return {
            value: { selected: chosen.name, previous, changed },
            text: `the active Profile is \`${chosen.name}\` now`,
          }
        },
      }
    },
    profile_create: onInstance(world, (at, request) => {
      const name = request.name ?? 'Default'
      const no = nameTaken(at, name)
      if (no) return no
      at.profiles.push(emptyProfile(name))
      return [`make the empty Profile \`${name}\``]
    }, (at) => ({ profile: at.profiles.at(-1)?.name ?? '' }), { undo: false }),
    profile_copy: changing(world, (at, request) => {
      const from = profileNamed(at, request.name)
      if (isRefusal(from)) return from
      const no = nameTaken(at, request.to)
      if (no) return no
      at.profiles.push({
        ...structuredClone(from),
        name: request.to,
      })
      return [
        `copy the Profile \`${from.name}\` to \`${request.to}\``,
        ...(request.with_saves
          ? ['copy its saves too']
          : []),
      ]
    }),
    profile_rename: changing(world, (at, request) => {
      const from = profileNamed(at, request.name)
      if (isRefusal(from)) return from
      const no = nameTaken(at, request.to)
      if (no) return no
      if (at.selected === from.name) return selected(from.name, 'renamed')
      const line = `rename the Profile \`${from.name}\` to \`${request.to}\``
      from.name = request.to
      return [line]
    }),
    profile_delete: changing(world, (at, request) => {
      const gone = profileNamed(at, request.name)
      if (isRefusal(gone)) return gone
      if (gone.name === at.selected) return selected(gone.name, 'deleted')
      at.profiles = at.profiles.filter((one) => one !== gone)
      return [`move the Profile \`${gone.name}\` to the trash`, 'it is kept there for 14 days']
    }),
    instance_undo: (request) => {
      const at = instanceOf(world, request)
      if (isRefusal(at)) return at
      const last = at.history.at(-1)
      const changes = last
        ? [`take back: ${last.about}`]
        : []
      return {
        changes,
        make: () => {
          if (last) {
            world.instances = world.instances.map((one) => one === at
              ? {
                  ...last.before,
                  history: at.history.slice(0, -1),
                }
              : one)
          }
          return {
            value: {
              changes,
              profile: at.selected,
              report: null,
              undo: false,
            },
            text: `done: ${changes.join('')}`,
          }
        },
      }
    },
  }
}
