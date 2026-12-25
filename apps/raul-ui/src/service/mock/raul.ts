// SPDX-License-Identifier: GPL-3.0-only
/* The made-up runs about the game itself and about Raul: the engine, the start of the game, its settings, the account, the updates. */
import type { EngineStatusOutcome, PlayOutcome, SettingsGameShowOutcomeOptionShown } from '../jobs.gen'
import type { Change, Changes, Scripts } from './script'
import type { Profile, World } from './world'
import { refused } from './script'
import { instanceOf, isRefusal, onInstance, profileOf } from './world'

const VERSION = '0.4.0'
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

export function raulReads(world: World): Scripts {
  return {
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
    * engine_status(request) {
      const at = instanceOf(world, request)
      if (isRefusal(at)) return at
      const value: EngineStatusOutcome = {
        instance: at.name,
        engine: 'nv-rs',
        engines: [
          {
            engine: 'nv-rs',
            chosen: true,
            ready: true,
            version: '1.2.0',
          },
          {
            engine: 'original',
            chosen: false,
            ready: true,
            version: '1.4.0.525',
            plugin_limit: 130,
          },
          {
            engine: 'nvengine',
            chosen: false,
            ready: false,
            note: 'it is not installed',
          },
        ],
        nv_rs: {
          active: '1.2.0',
          channel: world.raul.channel,
          installed: ['1.2.0'],
        },
      }
      return { value, text: `the Instance \`${at.name}\` is played with \`nv-rs\``, exit: 0 }
    },
    * game_space(request) {
      const at = instanceOf(world, request)
      if (isRefusal(at)) return at
      const free = { free_bytes: 142_000_000_000, total_bytes: 500_000_000_000 }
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
    * update_status() {
      return {
        value: {
          current: VERSION,
          check_at_start: world.raul.atStart,
          updatable: false,
          reason: 'the demo does not update itself',
        },
        text: `raul ${VERSION}`,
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

const NO_BACKUPS = refused('this demo makes no backup by itself')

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
      return {
        changes: [
          ...(request.no_backup
            ? []
            : ['back up the saves, unless the newest backup has them all']),
          `start the game with \`nv-rs\` and the Profile \`${lists.name}\``,
        ],
        steps: [
          'Building the Staging tree',
          'Starting the game',
          ...Array.from<string>({ length: 6 }).fill('The game is running'),
        ],
        make: () => {
          const value: PlayOutcome = {
            profile: lists.name,
            engine: 'nv-rs',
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
          return { value, text: `played the Profile \`${lists.name}\` with \`nv-rs\` for 95 seconds` }
        },
      }
    },
    engine_channel: ({ channel }) => turn('the engine channel', world.raul.channel, channel, () => {
      world.raul.channel = channel
    }),
    update_auto: ({ at_start }) => turn('the look for updates at the start', world.raul.atStart, at_start === 'on', () => {
      world.raul.atStart = at_start === 'on'
    }),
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
      if (key === 'backup.automatic') return NO_BACKUPS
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
      if (key === 'backup.automatic') return NO_BACKUPS
      return key === 'instance'
        ? refused('this demo keeps a current Instance')
        : folder(world, key, null)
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
