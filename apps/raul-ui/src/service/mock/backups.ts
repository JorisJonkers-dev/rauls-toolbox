// SPDX-License-Identifier: GPL-3.0-only
/* The made-up runs about the backups of a Profile and its saves. Both lie beside its lists, so an undo of a change does not take one
   back, as in the real ones. A saved version is a backup that is kept. */
import type { BackupListOutcomeSnapshotLine, SavesListOutcome } from '../jobs.gen'
import type { Failure } from '../types'
import type { Change, Changes, Scripts } from './script'
import type { Backup, Instance, Kept, Of, Profile, Save, World } from './world'
import { plural } from '../../parts/words'
import { refused } from './script'
import { bytesOf, keep } from './versions'
import { doneText, instanceOf, isRefusal, keyOf, profileOf } from './world'

interface Found { at: Instance; lists: Profile; kept: Kept; backups: Backup[] }

/* a time that none of these backups has yet */
const timeFor = (all: readonly { at: number }[]): number => Math.max(Math.floor(Date.now() / 1000), ...all.map((one) => one.at + 1))
/* the id of a backup is the time that it was made */
const idOf = (seconds: number): string => new Date(seconds * 1000).toISOString().replace(/[-:]|\.\d+/g, '')
function lineOf(one: Backup): BackupListOutcomeSnapshotLine {
  return {
    id: one.mo2
      ? `mo2-${idOf(one.at)}`
      : idOf(one.at),
    source: one.mo2 ? 'mo2' : 'nvmod',
    created_unix: one.at,
    files: one.mo2 ? 2 : 5,
    bytes: bytesOf(one),
    with_saves: !!one.withSaves,
    pinned: !!one.pinned,
    problem: null,
  }
}

function find(world: World, of: Of): Found | { failure: Failure } {
  const at = instanceOf(world, of)
  if (isRefusal(at)) return at
  const lists = profileOf(at, of)
  if (isRefusal(lists)) return lists
  const key = keyOf(at, lists)
  const kept = world.kept[key] ??= { lists: [], saves: [], copies: [] }
  const versions = (world.versions[key]?.all ?? []).map((one): Backup => ({ at: one.at, holds: one.holds, pinned: true }))
  return {
    at,
    lists,
    kept,
    backups: [
      ...kept.lists,
      ...versions,
    ].sort((a, b) => b.at - a.at),
  }
}
/* what each of these jobs says and does */
function change<T>(world: World, of: Of, edit: (found: Found) => { changes: string[]; make: () => T; text?: string } | { failure: Failure }): Change<T> | { failure: Failure } {
  const found = find(world, of)
  if (isRefusal(found)) return found
  const next = edit(found)
  return isRefusal(next)
    ? next
    : {
        changes: next.changes,
        make: () => ({
          value: next.make(),
          text: next.text ?? doneText(next.changes, false),
        }),
      }
}
function named({ backups }: Found, id: string): Backup | { failure: Failure } {
  return backups.find((one) => lineOf(one).id === id)
    ?? refused(`the profile has no backup \`${id}\` (see \`raul backup list\`)`)
}
function pinning(world: World, request: Of & { id: string }, pinned: boolean): Change<{ id: string; pinned: boolean; profile: string }> | { failure: Failure } {
  return change(world, request, (found) => {
    const one = named(found, request.id)
    if (isRefusal(one)) return one
    return {
      changes: [
        pinned
          ? `pin the backup \`${request.id}\` of the Profile \`${found.lists.name}\`, so that it is kept when old ones are removed`
          : `take the pin off the backup \`${request.id}\` of the Profile \`${found.lists.name}\``,
      ],
      make: () => {
        one.pinned = pinned
        return { id: request.id, pinned, profile: found.lists.name }
      },
    }
  })
}

const folderOf = ({ at, lists }: Found): string => `${at.folder}/profiles/${lists.name}/saves`
function saveLine(one: Save): SavesListOutcome['saves'][number] {
  return {
    name: one.name,
    size: one.size,
    modified: one.at,
    status: 'ok',
    problem: null,
    plugins: one.needs.length,
    player: one.player,
    cosave: false,
  }
}

export function backupReads(world: World): Scripts {
  return {
    * backup_list(request) {
      const found = find(world, request)
      if (isRefusal(found)) return found
      const snapshots = found.backups.map(lineOf)
      return {
        value: { profile: found.lists.name, snapshots },
        text: snapshots.map((one) => one.id).join('\n') || `the Profile \`${found.lists.name}\` has no backup yet`,
        exit: 0,
      }
    },
    * saves_list(request) {
      const found = find(world, request)
      if (isRefusal(found)) return found
      const saves = found.kept.saves.map(saveLine)
      return {
        value: {
          profile: found.lists.name,
          folder: folderOf(found),
          local: true,
          saves,
        },
        text: saves.map((one) => one.name).join('\n') || 'no saves',
        exit: 0,
      }
    },
    * saves_backups(request) {
      const found = find(world, request)
      if (isRefusal(found)) return found
      const backups = found.kept.copies.map((one) => ({
        id: one.id,
        created_unix: one.at,
        saves: one.saves.length,
        files: one.saves.length,
        bytes: one.saves.reduce((sum, save) => sum + save.size, 0),
        problem: null,
      })).reverse()
      return {
        value: { profile: found.lists.name, backups },
        text: backups.map((one) => one.id).join('\n') || 'no backups',
        exit: 0,
      }
    },
    * saves_check(request) {
      const found = find(world, request)
      if (isRefusal(found)) return found
      const active = found.lists.plugins.filter((one) => one.on).map((one) => one.name)
      const saves = found.kept.saves.map((one) => {
        const missing = one.needs.filter((name) => !active.includes(name))
        return {
          name: one.name,
          status: missing.length ? 'missing-plugins' : 'ok',
          missing,
          problem: null,
        }
      })
      const clean = saves.every((one) => !one.missing.length)
      return {
        value: {
          profile: found.lists.name,
          folder: folderOf(found),
          clean,
          active: active.length,
          saves,
        },
        text: saves.map((one) => `${one.name}  ${one.missing.length
          ? `needs ${one.missing.join(', ')}`
          : 'ok'}`).join('\n'),
        exit: clean ? 0 : 1,
      }
    },
  }
}

export function backupChanges(world: World): Changes {
  return {
    backup_create: (request) => change(world, request, ({ lists, kept, backups }) => {
      const at = timeFor(backups)
      const withSaves = !!request.with_saves
      return {
        changes: [
          `create a backup of the lists of the Profile \`${lists.name}\`${withSaves
            ? ', with its saves'
            : ''}`,
        ],
        make: () => {
          kept.lists.push({
            at,
            holds: keep(lists),
            withSaves,
          })
          return {
            profile: lists.name,
            id: idOf(at),
            files: 5,
            with_saves: withSaves,
          }
        },
      }
    }),
    backup_restore: (request) => change(world, request, (found) => {
      const { lists, kept } = found
      const one = named(found, request.id)
      if (isRefusal(one)) return one
      const at = timeFor(found.backups)
      return {
        changes: [
          `restore the lists of the Profile \`${lists.name}\` as the backup \`${request.id}\` has them`,
          ...(one.withSaves
            ? ['restore its saves too: a save of the same name is replaced, and any other one stays']
            : []),
          'the state of now is kept as a new backup first',
        ],
        make: () => {
          kept.lists.push({
            at,
            holds: keep(lists),
          })
          Object.assign(lists, structuredClone(one.holds))
          return {
            profile: lists.name,
            restored: request.id,
            pre_restore: idOf(at),
            files: 5,
            removed: [],
            staged_files: null,
          }
        },
      }
    }),
    backup_pin: (request) => pinning(world, request, true),
    backup_unpin: (request) => pinning(world, request, false),
    backup_prune: (request) => change(world, request, ({ lists, kept }) => {
      /* the newest one of each day stays */
      const day = (one: Backup): number => Math.floor(one.at / 86_400)
      const gone = kept.lists.filter((one) => !one.pinned && !one.mo2 && kept.lists.some((other) => day(other) === day(one) && other.at > one.at))
      const changes = gone.length
        ? [
            `remove ${plural(gone.length, 'backup')} of the Profile \`${lists.name}\` for good: ${gone.map((one) => idOf(one.at)).join(', ')}`,
            `${plural(kept.lists.length - gone.length, 'backup')} ${kept.lists.length - gone.length === 1
              ? 'is'
              : 'are'} kept`,
          ]
        : []
      return {
        changes,
        make: () => {
          kept.lists = kept.lists.filter((one) => !gone.includes(one))
          return {
            changes,
            profile: lists.name,
            report: null,
            undo: false,
          }
        },
      }
    }),
    saves_backup: (request) => change(world, request, (found) => {
      const { lists, kept } = found
      const at = timeFor(kept.copies)
      const id = idOf(at)
      return {
        changes: [`copy ${plural(kept.saves.length, 'save')} of the Profile \`${lists.name}\` in ${folderOf(found)} to a new backup`],
        make: () => {
          kept.copies.push({
            id,
            at,
            saves: structuredClone(kept.saves),
          })
          return {
            profile: lists.name,
            id,
            files: kept.saves.length,
            bytes: kept.saves.reduce((sum, one) => sum + one.size, 0),
            skipped_links: 0,
          }
        },
      }
    }),
    saves_restore: (request) => change(world, request, (found) => {
      const { lists, kept } = found
      const copy = request.id === 'latest'
        ? kept.copies.at(-1)
        : kept.copies.find((one) => one.id === request.id)
      if (!copy) return refused('there is no save backup yet')
      return {
        changes: [
          `restore the saves of the backup \`${copy.id}\` into ${folderOf(found)} for the Profile \`${lists.name}\``,
          kept.saves.length === 1
            ? 'the save that is there now is copied to a new backup first'
            : `the ${kept.saves.length} saves there now are copied to a new backup first`,
        ],
        make: () => {
          const at = timeFor(kept.copies)
          const id = idOf(at)
          const extra = kept.saves.filter((one) => !copy.saves.some((other) => other.name === one.name))
          kept.copies.push({ id, at, saves: kept.saves })
          kept.saves = [
            ...structuredClone(copy.saves),
            ...extra,
          ]
          return {
            profile: lists.name,
            restored: copy.id,
            pre_restore: id,
            files: copy.saves.length,
            kept_extra: extra.map((one) => one.name),
          }
        },
      }
    }),
    saves_delete: (request) => change(world, request, (found) => {
      const { at, lists, kept } = found
      const gone = kept.saves.filter((one) => request.saves.includes(one.name))
      if (gone.length < request.saves.length) return refused('that is no save of the folder; `raul saves list` shows them')
      return {
        changes: gone.map((one) => `move \`${one.name}\` of the Profile \`${lists.name}\` to the trash of the Instance`),
        text: `moved to the trash of the Instance: ${gone.map((one) => one.name).join(', ')}`,
        make: () => {
          kept.saves = kept.saves.filter((one) => !gone.includes(one))
          at.trash.push({
            about: plural(gone.length, 'save'),
            bytes: gone.reduce((sum, one) => sum + one.size, 0),
          })
          return {
            profile: lists.name,
            folder: folderOf(found),
            files: gone.map((one) => one.name),
            trashed_to: `${at.folder}/.nvmod/trash/saves/1`,
          }
        },
      }
    }),
  }
}
