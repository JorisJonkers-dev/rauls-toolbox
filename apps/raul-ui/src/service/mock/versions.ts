// SPDX-License-Identifier: GPL-3.0-only
/* The made-up runs about the saved versions of a Profile and its stable point. Both are kept beside the Instance, so an undo of a change
   does not undo one, as in the real one. */
import type { ProfileVersionsListOutcomeFileDifference } from '../jobs.gen'
import type { Failure } from '../types'
import type { Change, Changes, Scripts } from './script'
import type { Changed, Instance, Of, Profile, SavedVersion, StablePoint, World } from './world'
import { plural, sizeOf } from '../../parts/words'
import { refused } from './script'
import { doneText, instanceOf, isRefusal, keyOf, profileOf } from './world'

interface Refusal { failure: Failure }
interface Found { at: Instance; lists: Profile; key: string; versions: SavedVersion[]; current: SavedVersion | null; point: StablePoint | null }

function find(world: World, of: Of): Found | Refusal {
  const at = instanceOf(world, of)
  if (isRefusal(at)) return at
  const lists = profileOf(at, of)
  if (isRefusal(lists)) return lists
  const key = keyOf(at, lists)
  const saved = world.versions[key]
  return {
    at,
    lists,
    key,
    versions: saved?.all ?? [],
    current: saved?.all.find((one) => one.id === saved.current) ?? null,
    point: world.stable[key] ?? null,
  }
}
export const keep = ({ mods, plugins, game }: Profile): SavedVersion['holds'] => structuredClone({ mods, plugins, game: game ?? {} })
/* the setup that counts for the stable point: which Mods and plugins are on */
const setupOf = ({ mods, plugins }: Pick<Profile, 'mods' | 'plugins'>): string => JSON.stringify([mods, plugins].map((all) => all.filter((one) => one.on).map((one) => one.name)))
function differences(from: SavedVersion['holds'], to: Profile): ProfileVersionsListOutcomeFileDifference[] {
  const now = keep(to)
  return ([
    ['modlist.txt', 'mods'],
    ['plugins.txt', 'plugins'],
    ['FalloutPrefs.ini', 'game'],
  ] as const).filter(([, what]) => JSON.stringify(from[what]) !== JSON.stringify(now[what])).map(([file]) => ({ file, how: 'changed' }))
}
export const bytesOf = (one: Pick<SavedVersion, 'holds'>): number => 2_000 + JSON.stringify(one.holds).length
const files = (all: ProfileVersionsListOutcomeFileDifference[]): string => all.map(({ file, how }) => `\`${file}\` ${how}`).join(', ')
/* the changes since the stable point, the newest first */
function since({ at, point }: Found): string[] {
  return point
    ? at.history.slice(point.changes).map((one) => one.about).reverse()
    : []
}

/* what each of these jobs says and does */
function change(world: World, of: Of, edit: (found: Found) => { changes: string[]; make: () => void } | Refusal): Change<Changed> | Refusal {
  const found = find(world, of)
  if (isRefusal(found)) return found
  const next = edit(found)
  if (isRefusal(next)) return next
  return {
    changes: next.changes,
    make: () => {
      if (next.changes.length) next.make()
      return {
        value: {
          changes: next.changes,
          profile: found.lists.name,
          report: null,
          undo: false,
        },
        text: doneText(next.changes, false),
      }
    },
  }
}
function store(world: World, { key }: Found, all: SavedVersion[], current: string | null): void {
  world.versions[key] = { all, current }
}
function named({ versions }: Found, name: string): SavedVersion | Refusal {
  return versions.find((one) => one.id === name || one.name.toLowerCase() === name.toLowerCase())
    ?? refused(`the Profile has no version \`${name}\`; \`raul profile versions list\` shows those it has`)
}
const onNone = (): Refusal => refused('the Profile is not on a saved version yet; save it as one with `raul profile versions save <name>`')

function goBack(world: World, found: Found, to: SavedVersion): { changes: string[]; make: () => void } {
  const { at, lists, current, versions } = found
  const changed = differences(to.holds, lists)
  const gone = to.holds.mods.filter((one) => !one.separator && !(one.name in at.installed)).map((one) => one.name)
  return {
    changes: current === to && !changed.length
      ? []
      : [
          changed.length
            ? `restore the Profile \`${lists.name}\` to the version \`${to.name}\`: ${files(changed.map(({ file }) => ({ file, how: 'changed back' })))}`
            : `restore the version \`${to.name}\` of the Profile \`${lists.name}\`; every file is the same already`,
          ...gone.length
            ? [`the Instance no longer has ${plural(gone.length, 'mod')} of this version, so ${gone.length === 1
                ? 'it is'
                : 'they are'} missing: ${gone.join(', ')}`]
            : [],
          'the state of now is kept as a new backup first',
        ],
    make: () => {
      Object.assign(lists, structuredClone(to.holds))
      store(world, found, versions, to.id)
    },
  }
}

export function versionReads(world: World): Scripts {
  return {
    * profile_versions_list(request) {
      const found = find(world, request)
      if (isRefusal(found)) return found
      const { lists, versions, current, point } = found
      const changed = current
        ? differences(current.holds, lists)
        : []
      return {
        value: {
          profile: lists.name,
          current: current?.name ?? null,
          changed: current && changed.length > 0,
          differences: changed,
          versions: versions.map((one) => ({
            id: one.id,
            name: one.name,
            saved_at: one.at,
            current: one === current,
            stable: !!point && setupOf(one.holds) === point.setup,
            mods: one.holds.mods.filter((mod) => !mod.separator).length,
            enabled: one.holds.mods.filter((mod) => mod.on).length,
            plugins: one.holds.plugins.filter((plugin) => plugin.on).length,
            bytes: bytesOf(one),
          })),
        },
        text: versions.length
          ? versions.map((one) => `${one === current
              ? '*'
              : ' '} ${one.name}`).join('\n')
          : `the Profile \`${lists.name}\` has no saved version yet; save one with \`raul profile versions save <name>\``,
        exit: 0,
      }
    },
    * profile_stable_show(request) {
      const found = find(world, request)
      if (isRefusal(found)) return found
      const { lists, point } = found
      return {
        value: {
          profile: lists.name,
          recorded_at: point?.at ?? null,
          same_setup: point && point.setup === setupOf(lists),
          since: since(found),
          problem: null,
        },
        text: point
          ? `the Profile \`${lists.name}\` was recorded as stable; ${plural(since(found).length, 'change')} since`
          : `the Profile \`${lists.name}\` has no stable point yet; when it runs well, \`raul profile stable record\` records it`,
        exit: 0,
      }
    },
  }
}

export function versionChanges(world: World): Changes {
  const now = (): number => Math.floor(Date.now() / 1000)
  return {
    profile_versions_save: (request) => change(world, request, (found) => {
      const { lists, versions } = found
      const name = request.name.trim()
      if (!name || name.length > 60) return refused('the name of a version is 1 to 60 characters long')
      if (versions.some((one) => one.name.toLowerCase() === name.toLowerCase())) {
        return refused(`the Profile has a version \`${name}\` already; choose another name`)
      }
      return {
        changes: [`save the Profile \`${lists.name}\` as the version \`${name}\``],
        make: () => {
          const id = `v${++world.saved}`
          const next = {
            id,
            name,
            at: now(),
            holds: keep(lists),
          }
          store(world, found, [...versions, next], id)
        },
      }
    }),
    profile_versions_update: (request) => change(world, request, (found) => {
      const { lists, versions, current, point } = found
      if (!current) return onNone()
      const changed = differences(current.holds, lists)
      const stable = !!point && setupOf(current.holds) === point.setup
      if (stable && setupOf(lists) !== point.setup && !request.replace_stable) {
        return refused('the version has the setup that was recorded as stable, and an update would replace it. Nothing was changed; '
          + '`raul profile versions save <name>` keeps both, and --replace-stable updates it all the same')
      }
      return {
        changes: changed.length
          ? [
              `change the version \`${current.name}\` of the Profile \`${lists.name}\` to what the Profile is now: ${files(changed)}`,
              stable
                ? 'it was the stable setup; a backup keeps that, and `raul backup restore` restores it'
                : 'what the version was before is gone for good',
            ]
          : [],
        make: () => {
          const next = {
            ...current,
            at: now(),
            holds: keep(lists),
          }
          store(world, found, versions.map((one) => one === current
            ? next
            : one), current.id)
        },
      }
    }),
    profile_versions_discard: (request) => change(world, request, (found) => found.current
      ? goBack(world, found, found.current)
      : onNone()),
    profile_versions_revert: (request) => change(world, request, (found) => {
      const to = named(found, request.name)
      return isRefusal(to)
        ? to
        : goBack(world, found, to)
    }),
    profile_versions_delete: (request) => change(world, request, (found) => {
      const { lists, versions, current } = found
      const gone = named(found, request.name)
      if (isRefusal(gone)) return gone
      if (gone === current) {
        return refused(`the Profile is on the version \`${gone.name}\`, so it is not deleted; go to another one first with \`raul profile versions revert <version>\``)
      }
      return {
        changes: [`delete the version \`${gone.name}\` of the Profile \`${lists.name}\` for good, with its backup of ${sizeOf(bytesOf(gone))}`],
        make: () => store(world, found, versions.filter((one) => one !== gone), current?.id ?? null),
      }
    }),
    profile_stable_record: (request) => change(world, request, ({ at, lists, key }) => ({
      changes: [`record the Profile \`${lists.name}\` as stable as it is now`],
      make: () => {
        world.stable[key] = {
          at: now(),
          setup: setupOf(lists),
          changes: at.history.length,
        }
      },
    })),
    profile_stable_revert: (request) => change(world, request, (found) => {
      const { at, lists, point } = found
      if (!point) return refused(`the Profile \`${lists.name}\` has no stable point yet; when it runs well, \`raul profile stable record\` records it`)
      const undone = since(found)
      const before = at.history[point.changes]?.before
      if (!before) return refused('nothing changed since the Profile was recorded as stable')
      return {
        changes: [
          `restore the Profile \`${lists.name}\` to where it was recorded as stable: ${plural(undone.length, 'change')}`,
          ...undone.map((line) => `undo: ${line}`),
          'an undone change can only be made again by hand',
        ],
        make: () => {
          world.instances = world.instances.map((one) => one === at
            ? {
                ...before,
                history: at.history.slice(0, point.changes),
              }
            : one)
        },
      }
    }),
  }
}
