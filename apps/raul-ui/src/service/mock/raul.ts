// SPDX-License-Identifier: GPL-3.0-only
/* The made-up runs about the game itself and about Raul: the engine, the start of the game, its settings, the account, the updates. */
import type { PlayOutcome, SettingsGameShowOutcomeOptionShown } from '../jobs.gen'
import type { OutcomeOf } from '../types'
import type { Change, Changes, Scripts } from './script'
import type { Profile, World } from './world'
import { refused } from './script'
import { instanceOf, isRefusal, onInstance, profileOf } from './world'

/* the game settings that the demo shows, their value in a new Profile, and the line that holds each */
const GAME: [option: string, value: string, file: string, section: string, key: string][] = [
  [
    'resolution',
    '1920x1080',
    'FalloutPrefs.ini',
    'Display',
    'iSize W',
  ],
  [
    'window',
    'fullscreen',
    'FalloutPrefs.ini',
    'Display',
    'bFull Screen',
  ],
  [
    'frame-rate',
    '60',
    'Fallout.ini',
    'Display',
    'iFrameLimit',
  ],
  [
    'vsync',
    'on',
    'Fallout.ini',
    'Display',
    'iPresentInterval',
  ],
  [
    'fov',
    '75',
    'FalloutPrefs.ini',
    'Display',
    'fDefaultFOV',
  ],
  [
    'shadow',
    '3',
    'Fallout.ini',
    'Display',
    'fShadowDistance',
  ],
  [
    'volume',
    '80',
    'FalloutPrefs.ini',
    'Audio',
    'fAudioMasterVolume',
  ],
  [
    'music',
    'on',
    'FalloutPrefs.ini',
    'Audio',
    'bMusicEnabled',
  ],
  [
    'sensitivity',
    '5',
    'FalloutPrefs.ini',
    'Controls',
    'fMouseHeadingSensitivity',
  ],
  [
    'invert-y',
    'off',
    'FalloutPrefs.ini',
    'Controls',
    'bInvertYValues',
  ],
  [
    'subtitles',
    'off',
    'FalloutPrefs.ini',
    'Interface',
    'bGeneralSubtitles',
  ],
]
function optionsOf(lists: Profile): SettingsGameShowOutcomeOptionShown[] {
  return GAME.map(([option, first, file, section, key]) => {
    const value = lists.game?.[option] ?? first
    return {
      option,
      value,
      lines: [
        { file, section, key, value },
      ],
    }
  })
}
/* a change of one value of Raul's own */
function turn<T extends string | boolean>(what: string, old: T, next: T, set: () => void): Change<{ old: T; new: T }> {
  return {
    changes: old === next
      ? []
      : [`change ${what} from ${String(old)} to ${String(next)}`],
    make: () => {
      set()
      return {
        value: { old, new: next },
        text: `${what} is ${String(next)} now`,
      }
    },
  }
}

/* the store accounts of the demo: Steam, signed in, with both games. Its days are made up too. */
function accounts(world: World): { value: OutcomeOf<'account_status'>; text: string; exit: number } {
  const { steam } = world.raul
  const until = 1_802_592_000
  return {
    value: {
      stores: [
        {
          store: 'steam',
          signed_in: steam,
          ...steam && {
            check: {
              games: ['new-vegas', 'fallout3'],
              checked_at: 1_800_000_000,
              valid_until: until,
            },
          },
        },
        { store: 'gog', signed_in: false },
      ],
      instances: world.instances.map((at) => ({
        instance: at.name,
        needs: ['new-vegas'],
        ...steam
          ? { valid_until: until }
          : { why: 'nobody has shown on this machine that they own the game' },
      })),
      due: false,
    },
    text: steam
      ? 'signed in to Steam'
      : 'nobody is signed in to a store',
    exit: steam
      ? 0
      : 1,
  }
}

export function raulReads(world: World): Scripts {
  return {

    * account_status() {
      return accounts(world)
    },
    * account_renew() {
      yield { label: 'Asking Steam', done: 0, total: 1 }
      return world.raul.steam
        ? accounts(world)
        : refused('nobody is signed in to a store')
    },
    * settings_game_show(request) {
      const at = instanceOf(world, request)
      const lists = isRefusal(at)
        ? at
        : profileOf(at, request)
      return isRefusal(lists)
        ? lists
        : {
            value: {
              profile: lists.name,
              options: optionsOf(lists),
            },
            text: `the Profile \`${lists.name}\``,
            exit: 0,
          }
    },
    * game_space(request) {
      const free = { free_bytes: 142_000_000_000, total_bytes: 500_000_000_000 }
      if (request.game) {
        const name = request.instance ?? 'main'
        const at = `/games/raul-${name}`
        return {
          value: {
            instance: name,
            offered: 'next-to-the-game',
            folder: { folder: at, ...free },
            downloads: { folder: `${at}/downloads`, ...free },
            shared: true,
          },
          text: `a new Instance \`${name}\` in ${at}: 142 GB free`,
          exit: 0,
        }
      }
      const at = instanceOf(world, request)
      if (isRefusal(at)) return at
      return {
        value: {
          instance: at.name,
          folder: { folder: at.folder, ...free },
          downloads: { folder: `${at.folder}/downloads`, ...free },
          shared: true,
        },
        text: `${at.folder}: 142 GB free`,
        exit: 0,
      }
    },
    * account_nexus_key_status() {
      yield { label: 'Asking Nexus Mods', done: 0, total: 1 }
      return world.raul.key
        ? {
            value: {
              accepted: true,
              place: 'keyring',
              account: { name: 'demo-player', premium: true, supporter: false },
            },
            text: 'the key of demo-player, a Premium account, is in the keyring',
            exit: 0,
          }
        : {
            value: { accepted: false },
            text: 'there is no key',
            exit: 1,
          }
    },
  }
}

export function raulChanges(world: World): Changes {
  return {
    settings_game_set: onInstance(world, (at, request) => {
      const lists = profileOf(at, request)
      if (isRefusal(lists)) return lists
      const lines = optionsOf(lists).flatMap(({ option, value }) => {
        const next = Object.entries(request).find(([name]) => name.replace('_', '-') === option)?.[1] ?? value
        if (String(next) === value) return []
        lists.game = {
          ...lists.game,
          [option]: String(next),
        }
        return [`change \`${option}\` from ${value} to ${String(next)}`]
      })
      return lines
    }, (at) => ({
      profiles: [
        { profile: at.selected ?? '', lines: [] },
      ],
    }), { undo: false }),
    /* the game of this demo runs for some seconds, and ends by itself */
    play: (request) => {
      const at = instanceOf(world, request)
      if (isRefusal(at)) return at
      const lists = profileOf(at, request)
      if (isRefusal(lists)) return lists
      const engine = request.engine ?? at.engine
      if (engine === 'nvengine') {
        return refused('the engine `nvengine` cannot start the game: it is not installed. Nothing was started and nothing was changed; what works: `raul play --engine original` for this time, or `raul engine use original` for every time', {
          job: 'engine_use',
          request: { instance: at.name, engine: 'original' },
        })
      }
      return {
        changes: [
          ...(request.no_backup
            ? []
            : ['back up the saves, unless the newest backup has them all']),
          `start the game with \`${engine}\` and the Profile \`${lists.name}\``,
        ],
        steps: [
          'Building the Staging tree',
          'Starting the game',
          ...Array.from<string>({ length: 6 }).fill('The game is running'),
        ],
        make: () => {
          delete lists.unstaged
          const value: PlayOutcome = {
            profile: lists.name,
            engine,
            ended: 'quit',
            seconds: 95,
            collected: 0,
            engine_says: [],
            notes: [],
            saves: [
              {
                name: 'Demo save 1',
                folder: 'active',
                change: 'added',
                expected: true,
              },
            ],
            warnings: [],
          }
          return { value, text: `played the Profile \`${lists.name}\` with \`${engine}\` for 95 seconds` }
        },
      }
    },
    engine_channel: ({ channel }) => turn('the engine channel', world.raul.channel, channel, () => {
      world.raul.channel = channel
    }),
    update_auto: ({ at_start }) => turn('the look for updates at the start', world.raul.atStart, at_start === 'on', () => {
      world.raul.atStart = at_start === 'on'
    }),
    account_logout: ({ steam }) => {
      const signedIn = steam === true && world.raul.steam
      return {
        changes: signedIn
          ? ['sign out of Steam, and remove its session from this machine']
          : [],
        make: () => {
          if (signedIn) world.raul.steam = false
          return {
            value: {
              store: steam
                ? 'steam'
                : 'gog',
              was_signed_in: signedIn,
              ended_at_store: signedIn,
            },
            text: 'you are signed out',
          }
        },
      }
    },
    account_nexus_key_clear: () => ({
      changes: world.raul.key
        ? ['remove the key of Nexus Mods from the keyring']
        : [],
      make: () => {
        const removed = world.raul.key
        world.raul.key = false
        return {
          value: { removed, still_in_environment: false },
          text: 'the key is removed',
        }
      },
    }),
    config_set: ({ key, value }) => {
      if (key === 'backup.automatic') return backups(world, value)
      if (key !== 'instance') return folder(world, key, value)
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
    config_unset: ({ key }) => {
      if (key === 'backup.automatic') return backups(world, 'on')
      return key === 'instance'
        ? refused('this demo keeps a current Instance')
        : folder(world, key, null)
    },
  }
}
/* the backup before a change: a switch, so its value is one of two words */
function backups({ raul }: World, next: string): Change<{ key: 'backup.automatic'; old: string; new: string }> | ReturnType<typeof refused> {
  const key = 'backup.automatic'
  const old = raul.backups
    ? 'on'
    : 'off'
  if (next !== 'on' && next !== 'off') return refused(`${key} is \`on\` or \`off\`, not \`${next}\``)
  return {
    changes: old === next
      ? []
      : [`${key}: ${old} -> ${next}`],
    make: () => {
      raul.backups = next === 'on'
      return {
        value: { key, old, new: next },
        text: `${key}: ${old} -> ${next}`,
      }
    },
  }
}
function folder(world: World, key: 'game.newvegas' | 'game.fallout3', next: string | null): Change<{ key: typeof key; old: string | null; new: string | null }> | ReturnType<typeof refused> {
  const old = world.raul.folders[key]
  if (next !== null && !/^(?:\/|[a-z]:\\)/i.test(next)) return refused(`\`${next}\` is no folder with the game`)
  return {
    changes: old === next
      ? []
      : [`change \`${key}\` from ${old ?? 'nothing'} to ${next ?? 'nothing'}`],
    make: () => {
      world.raul.folders[key] = next
      return {
        value: { key, old, new: next },
        text: `${key} is ${next ?? 'not set'} now`,
      }
    },
  }
}
