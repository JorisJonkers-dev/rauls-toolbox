// SPDX-License-Identifier: GPL-3.0-only
/* The made-up runs about Mods: the Mod list, its groups, what the Mods share, the downloads with the questions of an installer, and
   the trash. */
import type { ModsConflictsOutcome, ModsListOutcomeModLine, ModsQuestionsOutcome } from '../jobs.gen'
import type { Changes, Scripts } from './script'
import type { Download, Installed, Instance, ModEntry, Of, Profile, World } from './world'
import { plural } from '../../parts/words'
import { refused } from './script'
import { CATEGORIES, changing, instanceOf, isRefusal, onProfile, profileOf } from './world'

type Refusal = ReturnType<typeof refused>
const END = '_separator'
const quoted = (names: string[]): string => names.map((name) => `\`${name}\``).join(', ')
const enabled = (lists: Profile): ModEntry[] => lists.mods.filter((one) => one.on && !one.separator)

/* where an entry goes: next to another one, to an end of the list, or to a position */
interface Place { before?: string | null; after?: string | null; top?: boolean; bottom?: boolean; position?: number | null }
function placeOf(mods: ModEntry[], to: Place): number | Refusal {
  const name = to.before ?? to.after
  if (name) {
    const at = mods.findIndex((one) => one.name === name)
    return at < 0
      ? refused(`\`${name}\` is not in the mod list`)
      : at + (to.before
        ? 0
        : 1)
  }
  if (to.position) return Math.min(to.position - 1, mods.length)
  return to.bottom
    ? mods.length
    : 0
}
function entryOf(lists: Profile, name: string): ModEntry | Refusal {
  return lists.mods.find((one) => one.name === name) ?? refused(`\`${name}\` is not in the mod list`)
}
/* the entries of a group with its separator, which closes it */
function groupOf(mods: ModEntry[], label: string): ModEntry[] {
  const end = mods.findIndex((one) => one.name === label + END)
  const above = mods.slice(0, Math.max(end, 0))
  const start = above.map((one) => !!one.separator).lastIndexOf(true) + 1
  return end < 0
    ? []
    : mods.slice(start, end + 1)
}
/* moves entries to a place of the list, and says what they passed */
function move(lists: Profile, moved: ModEntry[], to: Place): string[] | Refusal {
  const rest = lists.mods.filter((one) => !moved.includes(one))
  const at = placeOf(rest, to)
  if (typeof at !== 'number') return at
  const from = lists.mods.indexOf(moved[0] ?? { name: '', on: false })
  const passed = rest.slice(Math.min(from, at), Math.max(from, at))
  if (!passed.length) return []
  lists.mods = [
    ...rest.slice(0, at),
    ...moved,
    ...rest.slice(at),
  ]
  return [`these change their place because of it: ${quoted(passed.map((one) => one.name))}`]
}
/* A plugin follows its Mod: it is in the Load order while an enabled Mod has it. */
function followMods(at: Instance, lists: Profile): void {
  for (const { name } of enabled(lists)) {
    const plugin = at.installed[name]?.plugin
    if (plugin && !lists.plugins.some((one) => one.name === plugin)) lists.plugins.push({ name: plugin, on: true })
  }
  const there = new Set(enabled(lists).map((one) => at.installed[one.name]?.plugin))
  lists.plugins = lists.plugins.filter((one, i) => i === 0 || there.has(one.name))
}
function turn(lists: Profile, at: Instance, names: string[], on: boolean): string[] | Refusal {
  const turned: ModEntry[] = []
  for (const name of names) {
    const one = entryOf(lists, name)
    if (isRefusal(one)) return one
    if (one.on !== on) turned.push(one)
  }
  for (const one of turned) one.on = on
  followMods(at, lists)
  return turned.length
    ? [
        `${on
          ? 'enable'
          : 'disable'} ${quoted(turned.map((one) => one.name))} in the Profile \`${lists.name}\``,
      ]
    : []
}
/* the active Mods that need a plugin of this one */
function neededBy(at: Instance, lists: Profile, name: string): string[] {
  const plugin = at.installed[name]?.plugin
  return enabled(lists).filter((one) => plugin && one.name !== name && at.installed[one.name]?.needs?.includes(plugin)).map((one) => one.name)
}

/* the archive of a request, by its file name or by the path of it */
function downloadOf(at: Instance, archive: string): Download | Refusal {
  return at.downloads.find((one) => one.file === archive.split('/').at(-1)) ?? refused(`there is no archive \`${archive}\` in the downloads folder`)
}
/* the archive that a Mod was installed from */
function archiveOf(at: Instance, mod: string): Download | Refusal {
  return at.downloads.find((one) => one.from === mod) ?? refused(`the archive that the mod \`${mod}\` was installed from is not there any more`)
}
const idOf = (ask: { step: string; group: string }): string => `${ask.step}/${ask.group}`
/* the answers of `Step/Group=Option`, by question */
function answersOf(choose: string[]): Record<string, string[]> {
  const answers: Record<string, string[]> = {}
  for (const one of choose) {
    const [id = '', option] = one.split('=')
    ;(answers[id] ??= []).push(...(option
      ? [option]
      : []))
  }
  return answers
}
function chosenFiles(from: Download, answers: Record<string, string[]>): string[] {
  return (from.asks ?? []).flatMap((ask) => ask.options.filter((one) => answers[idOf(ask)]?.includes(one.name)).flatMap((one) => one.files))
}
/* `before` are the answers that the Mod was installed with: they are marked in the place of what the installer recommends */
function questionsOf(from: Download, choose: string[], before: Record<string, string[]> = {}): ModsQuestionsOutcome {
  const answers = answersOf(choose)
  const index = (from.asks ?? []).findIndex((ask) => !(idOf(ask) in answers))
  const open = from.asks?.[index]
  if (!open) {
    return {
      answers,
      plan: {
        answers,
        files: [
          ...from.holds.files,
          ...chosenFiles(from, answers),
        ].sort(),
        inferred: [],
      },
      step: null,
    }
  }
  return {
    answers,
    plan: null,
    step: {
      index,
      may_not_apply: false,
      module: from.file,
      step: open.step,
      groups: [
        {
          answered: false,
          decided: null,
          id: idOf(open),
          kind: open.one
            ? 'SelectExactlyOne'
            : 'SelectAny',
          max: open.one
            ? 1
            : open.options.length,
          min: open.one
            ? 1
            : 0,
          name: open.group,
          options: open.options.map((one) => ({
            name: one.name,
            description: one.description,
            dynamic: false,
            image: null,
            selected: before[idOf(open)]?.includes(one.name) ?? !!one.recommended,
            type: one.recommended
              ? 'Recommended'
              : 'Optional',
            usable: true,
          })),
        },
      ],
    },
  }
}

/* who has each file, the winner first */
function sharedFiles(at: Instance, lists: Profile): [path: string, mods: string[]][] {
  const having = new Map<string, string[]>()
  for (const { name } of enabled(lists)) {
    for (const path of at.installed[name]?.files ?? []) {
      having.set(path, [
        ...having.get(path) ?? [],
        name,
      ])
    }
  }
  return [...having].filter(([, mods]) => mods.length > 1)
}
/* the archives of the enabled Mods: the ones with an `.override` file win, the last of them first, and then the first in Load order */
function archivesOf(at: Instance, lists: Profile): object {
  const loaded = lists.plugins.filter((one) => one.on).flatMap((one) => enabled(lists).flatMap(({ name }) => {
    const { packed, plugin } = at.installed[name] ?? {}
    return packed && plugin === one.name
      ? [
          {
            ...packed,
            side: {
              mod: name,
              kind: 'archive',
              archive: plugin.replace(/esp$/, 'bsa'),
            },
          },
        ]
      : []
  }))
  const strongest = [
    ...loaded.filter((one) => one.override).reverse(),
    ...loaded.filter((one) => !one.override),
  ]
  const conflicts = [
    ...new Set(loaded.flatMap((one) => one.files)),
  ].flatMap((path) => {
    const [first, ...rest] = strongest.filter((one) => one.files.includes(path))
    const loose = enabled(lists).find(({ name }) => at.installed[name]?.files.includes(path))
    if (!first || (!loose && !rest.length)) return []
    const usual = loaded.find((one) => one.files.includes(path))
    return [
      {
        path,
        winner: loose
          ? { mod: loose.name, kind: 'loose' }
          : first.side,
        losers: (loose
          ? [first, ...rest]
          : rest).map((one) => one.side),
        rule: loose
          ? 'loose-over-archive'
          : first === usual
            ? 'archive-load-order'
            : 'override-file',
        unverified: true,
      },
    ]
  })
  return {
    archives: loaded.map(({ side, files }) => ({ name: side.archive, provider: side.mod, files: files.length })),
    conflicts,
    ...at.engine === 'original' && { override_files_need: 'the script extender plugin JIP LN, which this Profile does not have' },
  }
}
function conflictsOf(at: Instance, lists: Profile, archives: boolean): ModsConflictsOutcome {
  const shared = sharedFiles(at, lists)
  return {
    contested: shared.length,
    only: null,
    profile: lists.name,
    report: {
      profile: lists.name,
      mods: enabled(lists).map(({ name }) => ({
        name,
        wins: shared.filter(([, mods]) => mods[0] === name).length,
        losses: shared.filter(([, mods]) => mods.indexOf(name) > 0).length,
      })),
      conflicts: shared.map(([path, [winner, ...losers]]) => ({
        path,
        winner: { mod: winner, path },
        losers: losers.map((mod) => ({ mod, path })),
      })),
      ...archives && {
        archives: archivesOf(at, lists),
      },
    },
  }
}

export function modReads(world: World): Scripts {
  const read = (request: Of): { at: Instance; lists: Profile } | Refusal => {
    const at = instanceOf(world, request)
    if (isRefusal(at)) return at
    const lists = profileOf(at, request)
    return isRefusal(lists)
      ? lists
      : { at, lists }
  }
  return {
    * mods_list(request) {
      const found = read(request)
      if (isRefusal(found)) return found
      const { at, lists } = found
      const mods = lists.mods.map((one, i): ModsListOutcomeModLine => ({
        name: one.name,
        kind: one.separator
          ? 'separator'
          : 'mod',
        state: one.on
          ? 'enabled'
          : 'disabled',
        installed: one.separator || one.name in at.installed,
        position: i + 1,
        generated: !!at.installed[one.name]?.generated,
        group: lists.mods.slice(i).find((next) => next.separator)?.name.slice(0, -END.length) ?? null,
        categories: (at.installed[one.name]?.categories ?? []).map((id) => ({ id, name: CATEGORIES[id] ?? null })),
      }))
      return {
        value: { profile: lists.name, mods },
        text: mods.map((one) => `${one.state === 'enabled'
          ? '+'
          : '-'} ${one.name}`).join('\n'),
        exit: 0,
      }
    },
    * mods_conflicts(request) {
      yield { label: 'Reading the mods', done: 0, total: 1 }
      const found = read(request)
      if (isRefusal(found)) return found
      const value = conflictsOf(found.at, found.lists, !!request.archives)
      return { value, text: `${value.contested} files come from more than one source`, exit: 0 }
    },
    * mods_downloads_list(request) {
      const at = instanceOf(world, request)
      if (isRefusal(at)) return at
      return {
        value: {
          folder: `${at.folder}/downloads`,
          mods_without_archive: [],
          archives: at.downloads.map((one) => ({
            file: one.file,
            size: one.size,
            version: one.version,
            installed_as: one.from,
            state: one.hidden
              ? 'hidden'
              : one.from
                ? 'installed'
                : 'not-installed',
          })),
        },
        text: at.downloads.map((one) => one.file).join('\n'),
        exit: 0,
      }
    },
    * mods_questions(request) {
      const at = instanceOf(world, request)
      if (isRefusal(at)) return at
      const from = request.installed == null
        ? downloadOf(at, request.archive ?? '')
        : archiveOf(at, request.installed)
      if (isRefusal(from)) return from
      yield { label: 'Reading the archive', done: 0, total: 1 }
      const value = questionsOf(from, request.choose ?? [], at.installed[request.installed ?? '']?.answers)
      return {
        value,
        text: value.step
          ? `the step \`${value.step.step}\` has a question`
          : 'no question is open',
        exit: 0,
      }
    },
    * instance_trash(request) {
      const at = instanceOf(world, request)
      if (isRefusal(at)) return at
      const bytes = at.trash.reduce((sum, one) => sum + one.bytes, 0)
      return {
        value: {
          bytes,
          files: at.trash.length,
          changes: at.history.length,
          days: request.days ?? 14,
          keep: request.keep ?? 10,
          left_alone: [],
          due: [],
        },
        text: `the trash holds ${at.trash.length} files`,
        exit: 0,
      }
    },
  }
}

function install(at: Instance, lists: Profile, from: Download, name: string, holds: Installed, how: string, to: Place): string[] | Refusal {
  const there = lists.mods.find((one) => one.name === name)
  if (name in at.installed && how === 'refuse') return refused(`the Instance has a mod \`${name}\` already; replace it, add to it, or give this one another name`)
  const before = at.installed[name]
  at.installed[name] = how === 'merge' && before
    ? {
        ...holds,
        files: [
          ...new Set([
            ...before.files,
            ...holds.files,
          ]),
        ],
      }
    : holds
  from.from = name
  if (there) {
    there.on = true
  } else {
    const place = placeOf(lists.mods, to)
    if (typeof place !== 'number') return place
    lists.mods.splice(place, 0, { name, on: true })
  }
  followMods(at, lists)
  return [
    `${before
      ? how === 'merge'
        ? 'add to'
        : 'replace'
      : 'install'} the mod \`${name}\` from \`${from.file}\``,
    `${plural(holds.files.length, 'file')}, enabled in the Profile \`${lists.name}\``,
    ...(holds.plugin
      ? [`activate, at the end of the Load order: ${holds.plugin}`]
      : []),
  ]
}

export function modChanges(world: World): Changes {
  return {
    mods_enable: onProfile(world, (lists, request, at) => turn(lists, at, request.mods, true)),
    mods_disable: onProfile(world, (lists, request, at) => turn(lists, at, request.mods, false)),
    mods_reorder: onProfile(world, (lists, request) => {
      const one = entryOf(lists, request.name)
      if (isRefusal(one)) return one
      const lines = move(lists, [one], request)
      return isRefusal(lines) || !lines.length
        ? lines
        : [`change the place of \`${one.name}\` in the mod list of the Profile \`${lists.name}\``, ...lines]
    }),
    mods_category_set: changing(world, (at, request) => {
      const holds = at.installed[request.name]
      if (!holds) return refused(`the Instance has no mod \`${request.name}\``)
      const ids = (request.categories ?? []).map((word) => [word, Object.entries(CATEGORIES).find(([id, name]) => id === word || name.toLowerCase() === word.toLowerCase())?.[0]] as const)
      const unknown = ids.find(([, id]) => id === undefined)
      if (unknown) return refused(`the Instance has no category \`${unknown[0]}\`; it has ${Object.values(CATEGORIES).join(', ')}`)
      holds.categories = ids.map(([, id]) => Number(id))
      return [
        holds.categories.length
          ? `set the categories of the mod \`${request.name}\` to ${holds.categories.map((id) => `${CATEGORIES[id]} (${id})`).join(', ')}`
          : `clear the categories of the mod \`${request.name}\``,
      ]
    }),
    mods_remove: onProfile(world, (lists, request, at) => {
      const one = entryOf(lists, request.name)
      if (isRefusal(one)) return one
      const users = neededBy(at, lists, one.name)
      if (users.length && !request.force) return refused(`${quoted(users)} need a plugin of \`${one.name}\``)
      at.trash.push({ about: one.name, bytes: 4_200_000 })
      delete at.installed[one.name]
      for (const other of at.profiles) other.mods = other.mods.filter((entry) => entry.name !== one.name)
      for (const from of at.downloads) {
        if (from.from === one.name) from.from = null
      }
      followMods(at, lists)
      return [`uninstall the mod \`${one.name}\` (it goes to the trash)`]
    }),
    mods_rename: onProfile(world, (lists, { name, to }, at) => {
      const one = entryOf(lists, name)
      if (isRefusal(one)) return one
      const holds = at.installed[name]
      if (!holds || to in at.installed) return refused(`there is a mod \`${to}\` already`)
      delete at.installed[name]
      at.installed[to] = holds
      for (const other of at.profiles) {
        for (const entry of other.mods) {
          if (entry.name === name) entry.name = to
        }
      }
      for (const from of at.downloads) {
        if (from.from === name) from.from = to
      }
      return [`rename the mod \`${name}\` to \`${to}\``]
    }),
    mods_separator_add: onProfile(world, (lists, request) => {
      if (lists.mods.some((one) => one.name === request.label + END)) return refused(`there is a group \`${request.label}\` already`)
      const at = placeOf(lists.mods, request)
      if (typeof at !== 'number') return at
      lists.mods.splice(at, 0, { name: request.label + END, on: false, separator: true })
      return [`create the group \`${request.label}\``]
    }),
    mods_separator_rename: onProfile(world, (lists, request) => {
      const one = entryOf(lists, request.label + END)
      if (isRefusal(one)) return one
      one.name = request.to + END
      return [`rename the group \`${request.label}\` to \`${request.to}\``]
    }),
    mods_separator_remove: onProfile(world, (lists, request) => {
      const one = entryOf(lists, request.label + END)
      if (isRefusal(one)) return one
      lists.mods = lists.mods.filter((entry) => entry !== one)
      return [`delete the group \`${request.label}\``]
    }),
    mods_separator_move: onProfile(world, (lists, request) => {
      const group = groupOf(lists.mods, request.label)
      if (!group.length) return refused(`there is no group \`${request.label}\``)
      const lines = move(lists, group, {
        before: request.before
          ? groupOf(lists.mods, request.before)[0]?.name ?? ''
          : null,
        after: request.after
          ? request.after + END
          : null,
        top: !!request.top,
        bottom: !!request.bottom,
      })
      return isRefusal(lines) || !lines.length
        ? lines
        : [`move the group \`${request.label}\` with its mods`, ...lines]
    }),
    mods_downloads_install: onProfile(world, (lists, request, at) => {
      const from = downloadOf(at, request.archive)
      if (isRefusal(from)) return from
      const asked = questionsOf(from, request.choose ?? [])
      if (asked.step) return refused(`the installer asks something: the step \`${asked.step.step}\` has no answer yet`)
      const name = request.name || from.file.replace(/ [\d-]+\.7z$/, '')
      const holds = { ...from.holds, files: asked.plan?.files ?? [], answers: asked.answers }
      return install(at, lists, from, name, holds, request.on_conflict ?? 'refuse', request)
    }),
    mods_reconfigure: onProfile(world, (lists, request, at) => {
      const from = archiveOf(at, request.name)
      const holds = at.installed[request.name]
      if (isRefusal(from)) return from
      if (!holds) return refused(`there is no mod \`${request.name}\``)
      const { answers = {} } = holds
      const all = {
        ...answers,
        ...answersOf(request.choose ?? []),
      }
      if (JSON.stringify(all) === JSON.stringify(answers)) return []
      at.installed[request.name] = {
        ...holds,
        answers: all,
        files: [
          ...from.holds.files,
          ...chosenFiles(from, all),
        ].sort(),
      }
      return [`reinstall the mod \`${request.name}\` with other answers`]
    }),
    mods_downloads_hide: changing(world, (at, request) => {
      const one = downloadOf(at, request.archive)
      if (isRefusal(one)) return one
      one.hidden = true
      return [`mark the archive \`${one.file}\` as hidden`]
    }, { undo: false }),
    mods_downloads_forget: changing(world, (at, request) => {
      const one = downloadOf(at, request.archive)
      if (isRefusal(one)) return one
      at.downloads = at.downloads.filter((other) => other !== one)
      at.trash.push({ about: one.file, bytes: one.size })
      return [`move the archive \`${one.file}\` to the trash`]
    }, { undo: false }),
    instance_trash_empty: changing(world, (at) => {
      const n = at.trash.length
      at.trash = []
      at.history = []
      return n
        ? [`delete ${n} things from the trash for good`, 'the changes before this can no longer be undone']
        : []
    }, { undo: false }),
    instance_trash_clean: changing(world, () => [], { undo: false }),
  }
}
