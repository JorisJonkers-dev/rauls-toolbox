// SPDX-License-Identifier: GPL-3.0-only
/* The game settings in words, by the names that the job gives them, and what the player changed and has not applied yet. */
import type { OutcomeOf } from '../service'
import type { GameOpt } from './GameRow.vue'
import type { Opened } from './opened'
import { computed, shallowRef } from 'vue'
import { changes } from './change'

type Card = 'Display' | 'Graphics' | 'Audio' | 'Controls' | 'Gameplay'
interface Known {
  card: Card
  label: string
  help?: string
  /* the values to choose from, with their words; without them and without a range it is a switch */
  choices?: [value: string, text: string][]
  range?: [min: number, max: number, step: number, unit?: string]
}
export const CARDS: Card[] = [
  'Display',
  'Graphics',
  'Audio',
  'Controls',
  'Gameplay',
]
const same = (...values: string[]): [string, string][] => values.map((one) => [one, one])
const KNOWN: Record<string, Known | undefined> = {
  'resolution': {
    card: 'Display',
    label: 'Resolution',
    choices: same('1280x720', '1920x1080', '2560x1440', '3440x1440', '3840x2160'),
  },
  'window': {
    card: 'Display',
    label: 'Window',
    choices: [
      ['fullscreen', 'Full screen'],
      ['windowed', 'In a window'],
    ],
  },
  'frame-rate': {
    card: 'Display',
    label: 'Frames a second at most',
    choices: [
      ['0', 'No limit'],
      ...same('30', '60', '120', '144'),
    ],
  },
  'vsync': { card: 'Display', label: 'Wait for the display', help: 'No torn pictures, and a little more delay.' },
  'fov': {
    card: 'Display',
    label: 'Field of view',
    range: [60, 110, 1, '°'],
  },
  'upscaling': { card: 'Graphics', label: 'Upscaling', help: 'The picture is made larger from a smaller one.' },
  'look': {
    card: 'Graphics',
    label: 'Look',
    choices: [
      ['original', 'Original'],
      ['modern', 'Modern'],
    ],
  },
  'shadow': {
    card: 'Graphics',
    label: 'Shadow distance',
    help: 'From 1, near, to 5, very far.',
    range: [1, 5, 1],
  },
  'anisotropy': {
    card: 'Graphics',
    label: 'Texture filtering',
    choices: [
      ['1', 'Off'],
      ['4', '4x'],
      ['8', '8x'],
      ['16', '16x'],
    ],
  },
  'volume': {
    card: 'Audio',
    label: 'Volume',
    range: [0, 100, 1, '%'],
  },
  'music': { card: 'Audio', label: 'Music' },
  'sensitivity': {
    card: 'Controls',
    label: 'Mouse sensitivity',
    range: [1, 10, 0.1],
  },
  'mouse-acceleration': { card: 'Controls', label: 'Mouse acceleration' },
  'vertical-match': { card: 'Controls', label: 'Same speed up and down', help: 'The mouse is as fast up and down as it is sideways.' },
  'invert-y': { card: 'Controls', label: 'Swap up and down' },
  'subtitles': { card: 'Gameplay', label: 'Subtitles' },
}
type Shown = OutcomeOf<'settings_game_show'>['options'][number]

/* a setting as a row of the page: its value in the files, or the one the player chose since */
function rowOf(one: Shown, chosen: string | undefined): GameOpt & { card: Card } {
  const { card, label, help, choices, range }: Known = KNOWN[one.option] ?? { card: 'Gameplay', label: one.option }
  const value = chosen ?? one.value ?? ''
  /* a setting of a newer Raul that is no switch: its value is shown, and the command line changes it */
  const strange = !choices && !range && !['', 'on', 'off'].includes(value)
  const written = one.lines.filter((line) => line.value).map((line) => `${line.key}=${line.value}`).join(', ')
  return {
    card,
    note: chosen !== undefined
      ? 'Not applied yet'
      : one.value
        ? undefined
        : written || 'Not set',
    f: {
      id: one.option,
      label,
      help,
      locked: strange,
      type: choices || strange
        ? 'select'
        : range
          ? 'range'
          : 'sw',
      min: range?.[0],
      max: range?.[1],
      step: range?.[2],
      unit: range?.[3],
    },
    value: choices
      ? choices.find((other) => other[0] === value)?.[1] ?? value
      : range
        ? Number(value || range[0])
        : strange
          ? value
          : value === 'on',
    opts: [
      ...(strange || (value && choices?.every((other) => other[0] !== value))
        ? [value]
        : []),
      ...(choices ?? []).map((other) => other[1]),
    ],
  }
}

const draft = shallowRef<{ of: string; set: Record<string, string> }>({ of: '', set: {} })
export function useGameDraft(opened: Opened): {
  rows: (options: Shown[]) => (GameOpt & { card: Card })[]
  readonly dirty: boolean
  put: (options: Shown[], option: string, shown: string) => void
  revert: () => void
  apply: () => void
} {
  const of = computed(() => JSON.stringify(opened.of))
  /* a change is for the Profile in which it was made */
  const set = computed(() => draft.value.of === of.value
    ? draft.value.set
    : {})
  const revert = (): void => {
    draft.value = { of: '', set: {} }
  }
  return {
    rows: (options) => options.map((one) => rowOf(one, set.value[one.option])),
    get dirty() {
      return Object.keys(set.value).length > 0
    },
    put(options, option, shown) {
      const value = KNOWN[option]?.choices?.find((one) => one[1] === shown)?.[0] ?? shown
      const { [option]: _, ...rest } = set.value
      draft.value = {
        of: of.value,
        set: options.find((one) => one.option === option)?.value === value
          ? rest
          : { ...rest, [option]: value },
      }
    },
    revert,
    apply() {
      if (!opened.of) return
      const chosen = Object.entries(set.value).map(([option, value]) => [
        option.replace('-', '_'),
        /^[\d.]+$/.test(value)
          ? Number(value)
          : value,
      ])
      void changes.askAny({
        job: 'settings_game_set',
        request: {
          ...Object.fromEntries(chosen),
          ...opened.of,
        },
        title: 'Change the game settings?',
        ok: 'Apply',
        done: revert,
      })
    },
  }
}
