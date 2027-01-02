// SPDX-License-Identifier: GPL-3.0-only
/* The made-up runs about Mod lists: two that Raul carries, one that cannot be read, a collection of Nexus Mods, and what a run gets and
   installs of them. One archive is there already, one comes by itself, one the player gets, and one asks something. */
import type { ModlistFillOutcome, ModlistInstallOutcome, ModlistListOutcomeListLine, ModlistPlanOutcomeGet, ModlistWatchOutcomeByHand } from '../jobs.gen'
import type { Failure } from '../types'
import type { Change, Changes, Scripts } from './script'
import type { Download, Installed, Instance, Of, Profile, Question, World } from './world'
import { plural } from '../../parts/words'
import { refused } from './script'
import { BASE, emptyProfile, instanceOf, isRefusal, keyOf, onInstance, profileNamed, profileOf } from './world'

interface Refusal { failure: Failure }
interface ListMod {
  id: string
  name: string
  group: string | null
  version: string | null
  how?: string
  whyOff?: string
  get: ModlistPlanOutcomeGet
  holds: Installed
  asks?: Question[]
  /* what the list answers */
  answers?: string[]
}
interface MadeList { id: string; name: string; bundled: boolean; description: string; ttw: boolean; mods: ListMod[] }
type Asked = Of & { list?: string | null; file?: string | null; only?: string | null }

const PAGE = 'https://www.nexusmods.com/newvegas/mods/'
function holds(file: string): Installed {
  return {
    files: [file],
    categories: [],
  }
}
function nexus(id: string, name: string, group: string | null, version: string, file: string, page: number, size = 12_000_000): ListMod {
  return {
    id,
    name,
    group,
    version,
    get: {
      how: 'nexus',
      file_name: file,
      page: `${PAGE}${page}?tab=files`,
      size,
    },
    holds: holds(`textures/${id}.dds`),
  }
}
const RAIN: Question[] = [
  {
    step: 'Rain',
    group: 'How much',
    one: true,
    options: [
      {
        name: 'Light',
        description: 'A shower now and then.',
        files: ['textures/rain/light.dds'],
      },
      {
        name: 'Heavy',
        description: 'It hardly stops.',
        files: ['textures/rain/heavy.dds'],
      },
    ],
  },
  {
    step: 'Extras',
    group: 'Also install',
    one: false,
    options: [
      {
        name: 'Puddles',
        description: 'Water stays on the ground.',
        files: ['meshes/rain/puddle.nif'],
      },
      {
        name: 'Grey sky',
        description: 'Darker clouds.',
        files: ['textures/sky/clouds.dds'],
      },
    ],
  },
]
const LISTS: MadeList[] = [
  {
    id: 'demo-weather',
    name: 'Demo Weather',
    bundled: true,
    description: 'A made-up list: calm weather, warmer lights and a few better doors.',
    ttw: false,
    mods: [
      nexus('better-doors', 'Better Doors', 'Objects', '1.4', 'Better Doors 1-4.7z', 101),
      {
        ...nexus('lantern-core', 'Lantern Core', 'Objects', '2.0', 'Lantern Core 2-0.7z', 102, 18_200_000),
        holds: {
          files: ['Lantern Core.esm', 'meshes/lantern/base.nif'],
          plugin: 'Lantern Core.esm',
          needs: [BASE],
          categories: [2],
        },
      },
      nexus('soft-weather', 'Soft Weather', 'Weather', '1.0', 'Soft Weather 1-0.7z', 103),
      {
        ...nexus('rainy-season', 'Rainy Season', 'Weather', '0.9', 'Rainy Season 0-9.7z', 104, 64_000_000),
        holds: {
          files: ['Rainy Season.esp'],
          plugin: 'Rainy Season.esp',
          needs: [BASE],
          categories: [1],
        },
        asks: RAIN,
      },
      {
        id: 'warm-lights',
        name: 'Warm Lights',
        group: 'Weather',
        version: '3.1',
        get: {
          how: 'link',
          file_name: 'Warm Lights 3-1.7z',
          page: 'https://lights.example/warm-lights',
          size: 7_800_000,
        },
        holds: holds('textures/lights/warm.dds'),
      },
      {
        ...nexus('old-signs', 'Old Signs', null, '1.0', 'Old Signs 1-0.7z', 106),
        how: 'Take the main file, not the one for other languages.',
      },
      {
        ...nexus('heavy-fog', 'Heavy Fog', 'Weather', '1.0', 'Heavy Fog 1-0.7z', 107),
        whyOff: 'It hides what Soft Weather adds.',
      },
    ],
  },
  {
    id: 'demo-two-games',
    name: 'Demo Two Games',
    bundled: true,
    description: 'A made-up list for both games as one.',
    ttw: true,
    mods: [
      {
        id: 'both-games',
        name: 'Tale of Two Wastelands',
        group: null,
        version: null,
        get: { how: 'tool', maker: 'ttwright-rs' },
        holds: holds('TaleOfTwoWastelands.esm'),
      },
      nexus('long-road', 'Long Road', 'Places', '1.0', 'Long Road 1-0.7z', 201),
    ],
  },
]
const COLLECTION: MadeList = {
  id: 'demo-collection',
  name: 'Demo Collection',
  bundled: false,
  description: 'Demo Collection from Nexus Mods, revision 4.',
  ttw: false,
  mods: [
    nexus('soft-weather', 'Soft Weather', null, '1.0', 'Soft Weather 1-0.7z', 103),
    {
      ...nexus('green-fields', 'Green Fields', null, '2.2', 'Green Fields 2-2.7z', 301),
      answers: ['Look/Grass=Tall'],
      asks: [
        {
          step: 'Look',
          group: 'Grass',
          one: true,
          options: [
            {
              name: 'Short',
              description: 'As it was.',
              files: ['textures/grass/short.dds'],
            },
            {
              name: 'Tall',
              description: 'It moves in the wind.',
              files: ['textures/grass/tall.dds'],
            },
          ],
        },
      ],
    },
    {
      ...nexus('red-barn', 'Red Barn', null, '1.1', 'Red Barn 1-1.7z', 302),
      whyOff: 'The collection calls it optional.',
    },
  ],
}

function find(world: World, { list, file }: Asked): MadeList | Refusal {
  if (file) {
    return file.endsWith('.toml')
      ? {
          ...COLLECTION,
          id: 'from-a-file',
          name: 'A list from a file',
          description: 'A made-up list that stands for the file.',
        }
      : refused(`${file}: the Mod list could not be read`)
  }
  const all = [
    ...LISTS,
    ...world.collections.includes(COLLECTION.id)
      ? [COLLECTION]
      : [],
  ]
  return all.find((one) => one.id === list)
    ?? refused(`there is no list \`${list ?? ''}\`; \`raul modlist list\` shows the lists`)
}
const has = (lists: Profile, mod: ListMod): boolean => lists.mods.some((one) => one.name === mod.name)
const archiveOf = (at: Instance, mod: ListMod): Download | undefined => at.downloads.find((one) => one.file === mod.get.file_name)
const keyFor = (at: Instance, lists: Profile, list: MadeList, mod: ListMod): string => `${keyOf(at, lists)}/${list.id}/${mod.id}`
const isMade = (mod: ListMod): boolean => mod.get.how === 'tool'
function byHand(mod: ListMod): ModlistWatchOutcomeByHand {
  return {
    id: mod.id,
    name: mod.name,
    file: mod.get.file_name ?? null,
    how: mod.how ?? null,
    page: mod.get.page ?? null,
    why: 'Nexus Mods gives a download only to a Premium account or a click on its page',
  }
}
function bring(at: Instance, mod: ListMod): void {
  if (archiveOf(at, mod)) return
  at.downloads.push({
    file: mod.get.file_name ?? mod.id,
    size: mod.get.size ?? 0,
    version: mod.version ?? '',
    from: null,
    holds: mod.holds,
    ...(mod.asks && { asks: mod.asks }),
  })
}

interface Open { at: Instance; lists: Profile; list: MadeList; todo: ListMod[] }
/* the list, the Profile and what is missing there. A list for both games is refused before they are one. */
function open(world: World, at: Instance, request: Asked, own = false): Open | Refusal {
  const list = find(world, request)
  if (isRefusal(list)) return list
  const mine = own
    ? at.profiles.find((one) => one.name === list.name)
    : undefined
  const lists = mine ?? (own
    ? emptyProfile(list.name)
    : profileOf(at, request))
  if (isRefusal(lists)) return lists
  if (own && !mine) at.profiles.push(lists)
  if (list.ttw && !list.mods.filter(isMade).every((mod) => has(lists, mod))) {
    return refused(`the list \`${list.id}\` needs Tale of Two Wastelands, and the Instance does not have it. Nothing was changed; \`raul ttw install\` makes it from your own copies of the games`)
  }
  if (request.only && !list.mods.some((mod) => mod.id === request.only)) return refused(`the list has no Mod \`${request.only}\``)
  return {
    at,
    lists,
    list,
    todo: list.mods.filter((mod) => (request.only
      ? mod.id === request.only
      : !mod.whyOff && !has(lists, mod))),
  }
}

const answersOf = (world: World, { at, lists, list }: Omit<Open, 'todo'>, mod: ListMod): string[] | null => world.answers[keyFor(at, lists, list, mod)] ?? mod.answers ?? null
function filesOf(mod: ListMod, answers: string[]): string[] {
  return (mod.asks ?? []).flatMap((asked) => asked.options
    .filter((option) => answers.includes(`${asked.step}/${asked.group}=${option.name}`))
    .flatMap((option) => option.files))
}

/* puts in what is there, in the order of the list */
function install(world: World, from: Open): ModlistInstallOutcome {
  const { at, lists, list, todo } = from
  const said: ModlistInstallOutcome = {
    list: list.id,
    profile: lists.name,
    downloads: `${at.folder}/downloads`,
    present: list.mods.filter((mod) => has(lists, mod)).length,
    went_in: [],
    missing: [],
    waiting: [],
    failed: [],
    left: [],
    elsewhere: [],
    by_hand: [],
    first: [],
    remarks: [],
    groups: null,
    picks: null,
    sorted: false,
    unfinished: false,
  }
  for (const mod of todo) {
    const { id, name } = mod
    const answers = answersOf(world, from, mod)
    if (!archiveOf(at, mod)) {
      said.missing.push({ id, name, why: `\`${mod.get.file_name}\` is not there` })
    } else if (mod.asks && !answers) {
      const [first] = mod.asks
      said.waiting.push({ id, name, why: `the installer asks \`${first?.step}/${first?.group}\`, which the collection does not answer` })
    } else {
      at.installed[name] = {
        ...mod.holds,
        files: [
          ...mod.holds.files,
          ...filesOf(mod, answers ?? []),
        ],
      }
      if (!has(lists, mod)) lists.mods.unshift({ name, on: true })
      if (mod.holds.plugin && !lists.plugins.some((one) => one.name === mod.holds.plugin)) lists.plugins.push({ name: mod.holds.plugin, on: true })
      said.went_in.push({
        id,
        name,
        archive: mod.get.file_name ?? '',
        off: false,
      })
    }
  }
  return said
}
const names = (mods: { name: string }[]): string => mods.map((mod) => mod.name).join(', ')
function planned(done: ModlistInstallOutcome): string[] {
  return [
    ...(done.went_in.length
      ? [`install ${plural(done.went_in.length, 'mod')} into the Profile \`${done.profile}\`, in the order of the list: ${names(done.went_in)}`]
      : []),
    ...(done.went_in.length
      ? done.waiting.map((one) => `\`${one.name}\` stays out as long as nobody answers its installer: ${one.why}`)
      : []),
  ]
}

/* one change of a list to an Instance. What it did is told beside the lines of its plan. */
function changeList<R extends Asked, T>(
  world: World,
  edit: (from: Open, request: R) => { lines: string[]; value: T; text: string; exit?: number },
  how: { undo?: boolean; own?: (request: R) => boolean; steps?: string[]; stopped?: (request: R) => void } = {},
): (request: R) => Change<T> | Refusal {
  return (request) => {
    let did: ReturnType<typeof edit> | null = null
    const change = onInstance<R, T | null>(world, (at) => {
      const from = open(world, at, request, how.own?.(request))
      if (isRefusal(from)) return from
      did = edit(from, request)
      return did.lines
    }, () => null, {
      ...(how.undo !== undefined && { undo: how.undo }),
      ...(how.steps && { steps: how.steps }),
    })(request)
    if (isRefusal(change) || !did) {
      return isRefusal(change)
        ? change
        : refused('nothing is known about this list')
    }
    const { value, text, exit }: ReturnType<typeof edit> = did
    return {
      ...change,
      ...(how.stopped && {
        stopped: () => how.stopped?.(request),
      }),
      make: () => {
        change.make()
        return {
          value,
          text,
          exit: exit ?? 0,
        }
      },
    }
  }
}

/* what Raul downloads by itself, and what a person gets */
function fetch({ at, todo, lists, list }: Open, pages: boolean): ModlistFillOutcome['fetched'] & { list: string; profile: string } {
  const away = todo.filter((mod) => !archiveOf(at, mod) && !isMade(mod))
  const own = away.filter((mod) => mod.get.how === 'link')
  const rest = away.filter((mod) => mod.get.how !== 'link')
  for (const mod of own) bring(at, mod)
  return {
    list: list.id,
    profile: lists.name,
    downloads: `${at.folder}/downloads`,
    there: todo.filter((mod) => !away.includes(mod)).map((mod) => mod.name),
    got: own.map((mod) => ({ id: mod.id, name: mod.name, file: mod.get.file_name ?? '' })),
    failed: [],
    by_hand: rest.map(byHand),
    opened: pages ? rest.length : 0,
    paused: null,
  }
}
function fetchLines(got: ReturnType<typeof fetch>): string[] {
  return [
    ...(got.got.length
      ? [`download ${plural(got.got.length, 'archive')} into ${got.downloads}: ${names(got.got)}`]
      : []),
    ...(got.opened
      ? ['open the pages of the files that you get yourself in the browser, 10 at most']
      : []),
  ]
}
const DOWNLOADING = [
  'Warm Lights 3-1.7z',
  'Warm Lights 3-1.7z',
  'Checking the archives',
  'Installing Lantern Core',
  'Installing Warm Lights',
  'Writing the profile',
]

function groupsOf(world: World, from: Omit<Open, 'todo'>, mod: ListMod): { step: string; groups: { id: string; name: string; one: boolean; decided: boolean; source: 'baked' | 'default'; options: { name: string; description: string; chosen: boolean; usable: boolean }[] }[] }[] {
  const answers = answersOf(world, from, mod)
  return (mod.asks ?? []).map((asked) => ({
    step: asked.step,
    groups: [
      {
        id: `${asked.step}/${asked.group}`,
        name: asked.group,
        one: asked.one,
        decided: false,
        source: answers ? 'baked' : 'default',
        options: asked.options.map((option) => ({
          name: option.name,
          description: option.description,
          chosen: answers?.includes(`${asked.step}/${asked.group}=${option.name}`) ?? false,
          usable: true,
        })),
      },
    ],
  }))
}

function lineOf(one: MadeList): ModlistListOutcomeListLine {
  return {
    id: one.id,
    name: one.name,
    bundled: one.bundled,
    mods: one.mods.length,
    problem: null,
  }
}

export function listReads(world: World): Scripts {
  const listed = (mod: ListMod, at: number): Omit<ListMod, 'holds' | 'asks' | 'answers' | 'whyOff' | 'how'> & { position: number; enabled: boolean; choices: boolean; why_off: string | null; how: string | null } => ({
    id: mod.id,
    name: mod.name,
    group: mod.group,
    version: mod.version,
    get: mod.get,
    position: at + 1,
    enabled: !mod.whyOff,
    choices: !!mod.answers,
    how: mod.how ?? null,
    why_off: mod.whyOff ?? null,
  })
  return {
    * modlist_list() {
      const lists = [
        ...LISTS.map(lineOf),
        ...world.collections.map((id) => id === COLLECTION.id
          ? lineOf(COLLECTION)
          : {
              id,
              name: null,
              bundled: false,
              mods: 0,
              problem: 'line 12 is not finished',
            }),
      ]
      return {
        value: { lists, deleted: world.deleted },
        text: lists.map((one) => one.name === null
          ? `${one.id}: cannot be read: ${one.problem}`
          : `${one.id}: ${one.name}, ${plural(one.mods, 'mod')}`).join('\n'),
        exit: 0,
      }
    },
    * modlist_show(request) {
      const list = find(world, request)
      if (isRefusal(list)) return list
      return {
        value: {
          id: list.id,
          name: list.name,
          description: list.description,
          ttw: list.ttw,
          requires: list.ttw
            ? ['fnv', 'fo3']
            : ['fnv'],
          mods: list.mods.map(listed),
        },
        text: `${list.name}: ${plural(list.mods.length, 'mod')}`,
        exit: 0,
      }
    },
    * modlist_plan(request) {
      const at = instanceOf(world, request)
      if (isRefusal(at)) return at
      const lists = profileOf(at, request)
      if (isRefusal(lists)) return lists
      const list = find(world, request)
      if (isRefusal(list)) return list
      const mods = list.mods.map((mod, i) => ({
        ...listed(mod, i),
        state: has(lists, mod)
          ? 'present' as const
          : mod.whyOff
            ? 'skipped' as const
            : 'missing' as const,
      }))
      const count = (state: string): number => mods.filter((mod) => mod.state === state).length
      const counts = {
        present: count('present'),
        missing: count('missing'),
        skipped: count('skipped'),
      }
      return {
        value: {
          list: list.id,
          profile: lists.name,
          counts,
          mods,
        },
        text: `the Profile \`${lists.name}\` has ${counts.present} of the Mods of \`${list.id}\` and lacks ${counts.missing}`,
        exit: counts.missing ? 1 : 0,
      }
    },
    * modlist_masters(request) {
      const at = instanceOf(world, request)
      if (isRefusal(at)) return at
      const lists = profileOf(at, request)
      if (isRefusal(lists)) return lists
      const list = find(world, request)
      if (isRefusal(list)) return list
      const active = new Set(lists.plugins.filter((one) => one.on).map((one) => one.name))
      const plugins = Object.entries(at.installed).flatMap(([from, { plugin, needs }]) => plugin && active.has(plugin)
        ? [
            { plugin, from, masters: needs ?? [] },
          ]
        : [])
      const gone = [
        ...new Set(plugins.flatMap((one) => one.masters)),
      ].filter((name) => !active.has(name))
      return {
        value: {
          profile: lists.name,
          plugins,
          missing: gone.map((master) => ({
            master,
            brought_by: list.mods.find((mod) => mod.holds.plugin === master)?.name ?? null,
            plugins: plugins.filter((one) => one.masters.includes(master)).map((one) => one.plugin),
          })),
        },
        text: gone.length
          ? `missing: ${gone.join(', ')}`
          : 'nothing is missing',
        exit: gone.length ? 1 : 0,
      }
    },
  }
}

const without = (all: string[], id: string): string[] => all.filter((one) => one !== id)

export function listChanges(world: World): Changes {
  return {
    modlist_delete({ list: id }) {
      if (LISTS.some((one) => one.id === id)) return refused(`Raul carries the list \`${id}\` itself, so it is not deleted`)
      if (!world.collections.includes(id)) return refused(`no Mod list is called \`${id}\``)
      return {
        changes: [
          `delete the saved list \`${id}\``,
          ...world.deleted.includes(id)
            ? [`the list \`${id}\` that was deleted before this one is then gone for good`]
            : [],
        ],
        make: () => {
          world.collections = without(world.collections, id)
          world.deleted = [
            ...without(world.deleted, id),
            id,
          ]
          return {
            value: { list: id, file: `/home/demo/raul/collections/deleted/${id}.toml` },
            text: `deleted the list \`${id}\`\nto have it back: \`raul modlist restore ${id}\``,
          }
        },
      }
    },
    modlist_restore({ list: id }) {
      if (!world.deleted.includes(id)) return refused(`no Mod list is called \`${id}\``)
      if (world.collections.includes(id)) return refused(`there is a list called \`${id}\` again, so the deleted one is not restored`)
      return {
        changes: [`put the deleted list \`${id}\` back`],
        make: () => {
          world.deleted = without(world.deleted, id)
          world.collections.push(id)
          return {
            value: { list: id, file: `/home/demo/raul/collections/${id}.toml` },
            text: `the list \`${id}\` is back`,
          }
        },
      }
    },
    modlist_nexus(request) {
      if (!request.link.includes('/collections/')) {
        return refused('This is not a link to a New Vegas collection on Nexus Mods. It looks like https://www.nexusmods.com/newvegas/collections/<name>')
      }
      const files = COLLECTION.mods
      return {
        looks: ['Asking for the collection'],
        changes: request.save
          ? [`save the collection \`${COLLECTION.name}\`, revision 4, as the list \`${COLLECTION.id}\``]
          : [],
        make: () => {
          if (request.save && !world.collections.includes(COLLECTION.id)) world.collections.push(COLLECTION.id)
          return {
            value: {
              id: COLLECTION.id,
              name: COLLECTION.name,
              revision: 4,
              saved: !!request.save,
              ttw: false,
              total_size: files.reduce((sum, mod) => sum + (mod.get.size ?? 0), 0),
              files: files.map((mod, i) => ({
                file_id: String(900 + i),
                mod: mod.name,
                mod_id: String(100 + i),
                name: mod.get.file_name ?? '',
                optional: !!mod.whyOff,
                size: mod.get.size ?? 0,
                version: mod.version ?? '',
              })),
            },
            text: `saved as the list \`${COLLECTION.id}\``,
          }
        },
      }
    },
    modlist_choices(request) {
      const at = instanceOf(world, request)
      if (isRefusal(at)) return at
      const lists = profileOf(at, request)
      if (isRefusal(lists)) return lists
      const list = find(world, request)
      if (isRefusal(list)) return list
      const from = { at, lists, list }
      const mod = request.mod
        ? list.mods.find((one) => one.id === request.mod)
        : undefined
      if (request.mod && !mod) return refused(`the list has no Mod \`${request.mod}\``)
      if (mod?.asks && !archiveOf(at, mod)) {
        return refused(`the archive of \`${mod.name}\` is not in ${at.folder}/downloads, so its questions cannot be read. \`raul modlist fetch ${list.id}\` says where it comes from`)
      }
      const key = mod
        ? keyFor(at, lists, list, mod)
        : ''
      const changed = mod && request.clear
        ? `drop your answers for \`${mod.name}\` in the Profile \`${lists.name}\``
        : mod && request.choose?.length
          ? `keep your answers for \`${mod.name}\` in the Profile \`${lists.name}\`, for the next install from the list`
          : null
      return {
        changes: changed
          ? [changed]
          : [],
        make: () => {
          if (mod && request.clear) {
            delete world.answers[key]
          } else if (mod && request.choose?.length) {
            const of = (answer: string): string => answer.split('=')[0] ?? ''
            const given = new Set(request.choose.map(of))
            world.answers[key] = [
              ...(answersOf(world, from, mod) ?? []).filter((answer) => !given.has(of(answer))),
              ...request.choose,
            ]
          }
          const shown = mod
            ? [mod]
            : list.mods.filter((one) => one.asks && archiveOf(at, one))
          return {
            value: {
              list: list.id,
              profile: lists.name,
              changed,
              mods: shown.map((one) => {
                const own = keyFor(at, lists, list, one) in world.answers
                const nobody = !answersOf(world, from, one)
                return {
                  id: one.id,
                  name: one.name,
                  archive: one.get.file_name ?? null,
                  answered_by: own
                    ? 'person'
                    : nobody ? 'nobody' : 'list',
                  installed: one.name in at.installed,
                  message: null,
                  problems: nobody && (mod || request.check)
                    ? (one.asks ?? []).filter((asked) => asked.one).map((asked) => ({
                        kind: 'unanswered' as const,
                        question: `${asked.step}/${asked.group}`,
                        detail: `the installer asks \`${asked.step}/${asked.group}\`, and nobody answered it`,
                      }))
                    : [],
                }
              }),
              steps: mod
                ? groupsOf(world, from, mod)
                : [],
            },
            text: changed
              ? `done: ${changed}`
              : 'nothing to change',
          }
        },
      }
    },
    modlist_fetch: changeList(world, (from, request) => {
      const value = fetch(from, !!request.open)
      return {
        lines: fetchLines(value),
        value,
        text: `${plural(value.got.length, 'archive')} came, ${plural(value.by_hand.length, 'file')} for you to get`,
        exit: value.by_hand.length ? 1 : 0,
      }
    }, {
      undo: false,
      steps: DOWNLOADING.slice(0, 3),
    }),
    modlist_watch: changeList(world, (from) => {
      const { at, list, lists, todo } = from
      const got = todo.filter((mod) => !archiveOf(at, mod) && mod.get.how === 'nexus')
      for (const mod of got) bring(at, mod)
      const folders = ['/home/you/Downloads']
      return {
        lines: got.length
          ? [`copy ${plural(got.length, 'missing file')} into ${at.folder}/downloads as they come into ${folders.join()}`]
          : [],
        value: {
          list: list.id,
          profile: lists.name,
          downloads: `${at.folder}/downloads`,
          folders,
          got: got.map((mod) => ({ id: mod.id, name: mod.name, file: mod.get.file_name ?? '' })),
          refused: [],
          waiting: [],
        },
        text: `${plural(got.length, 'archive')} ${got.length === 1
          ? 'was'
          : 'were'} copied`,
      }
    }, {
      undo: false,
      steps: ['Looking in /home/you/Downloads', 'Checking what came'],
    }),
    modlist_fill: changeList(world, (from, request) => {
      const fetched = fetch(from, !!request.open)
      const installed = install(world, from)
      return {
        lines: [
          ...fetchLines(fetched),
          ...planned(installed),
        ],
        value: { fetched, installed },
        text: `${plural(installed.went_in.length, 'mod')} went into the Profile \`${installed.profile}\``,
        exit: installed.waiting.length || installed.missing.length
          ? 1
          : 0,
      }
    }, {
      own: (request) => !!request.new_profile,
      steps: DOWNLOADING,
      /* what came before the stop is there */
      stopped: (request) => {
        const at = instanceOf(world, request)
        const list = find(world, request)
        if (isRefusal(at) || isRefusal(list)) return
        for (const mod of list.mods) {
          if (mod.get.how === 'link') bring(at, mod)
        }
      },
    }),
    modlist_install: changeList(world, (from, request) => {
      const value = install(world, {
        ...from,
        todo: from.todo.filter((mod) => request.again || !has(from.lists, mod)),
      })
      return {
        lines: planned(value),
        value,
        text: `${plural(value.went_in.length, 'mod')} went into the Profile \`${value.profile}\``,
        exit: value.waiting.length || value.missing.length
          ? 1
          : 0,
      }
    }, {
      own: (request) => !!request.new_profile,
      steps: ['Reading the archives', 'Installing'],
    }),
    modlist_enable: changeList(world, ({ list, lists }, { off }) => {
      const turned = lists.mods.filter((one) => one.on === !!off && list.mods.some((mod) => mod.name === one.name && !(mod.whyOff && !off)))
      for (const one of turned) one.on = !off
      return {
        lines: turned.length
          ? [`${off ? 'disable' : 'enable'} ${plural(turned.length, 'mod')} of \`${list.id}\` in the Profile \`${lists.name}\`: ${names(turned)}`]
          : [],
        value: {
          list: list.id,
          profile: lists.name,
          mods: turned.map((one) => one.name),
          on: !off,
          kept_off: [],
          present: list.mods.filter((mod) => has(lists, mod)).length,
        },
        text: `done: ${plural(turned.length, 'mod')} ${turned.length === 1
          ? 'is'
          : 'are'} ${off ? 'disabled' : 'enabled'}`,
      }
    }),
    modlist_export(request) {
      const at = instanceOf(world, request)
      if (isRefusal(at)) return at
      const lists = profileNamed(at, request.profile ?? at.selected ?? '')
      if (isRefusal(lists)) return lists
      const known = new Set(LISTS.flatMap((list) => list.mods.map((mod) => mod.name)))
      const mods = lists.mods.filter((one) => !one.separator)
      const name = request.name ?? lists.name
      return {
        changes: request.output
          ? [`write the list \`${name}\` with ${plural(mods.length, 'mod')} into ${request.output}`]
          : [],
        make: () => {
          if (request.output) world.written.push(request.output)
          return {
            value: {
              id: name.toLowerCase().replace(/[^a-z\d]+/g, '-'),
              profile: lists.name,
              mods: mods.length,
              picks: 0,
              by_hand: mods.filter((one) => !known.has(one.name)).map((one) => one.name),
              damaged: [],
              text: '',
              written: request.output ?? null,
            },
            text: `done: the list is in ${request.output}`,
          }
        },
      }
    },
  }
}
