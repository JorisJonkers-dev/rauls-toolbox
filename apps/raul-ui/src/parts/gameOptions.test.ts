// SPDX-License-Identifier: GPL-3.0-only
/* The rows of the game settings, and the draft that waits for Apply. */
import type { Opened } from './opened'
import assert from 'node:assert/strict'
import { it } from 'node:test'
import { useGameDraft } from './gameOptions'

const options = [
  { option: 'window', value: 'windowed', lines: [] },
  {
    option: 'music',
    value: null,
    lines: [
      {
        file: 'a.ini',
        section: 'Audio',
        key: 'bMusic',
        value: '7',
      },
    ],
  },
  { option: 'colour-of-hats', value: 'on', lines: [] },
  { option: 'size-of-hats', value: '7', lines: [] },
]
function openedAs(profile: string): Opened {
  return {
    of: { instance: 'Demo', profile },
    instance: 'Demo',
    instances: [],
    profiles: [],
    wait: null,
  }
}

it('a value is shown in words, and one that is written by hand or unknown says so', () => {
  const rows = useGameDraft(openedAs('One')).rows(options).map((row) => [row.f.label, row.value, row.note])
  assert.deepEqual(rows, [
    ['Window', 'In a window', undefined],
    ['Music', false, 'bMusic=7'],
    ['colour-of-hats', true, undefined],
    ['size-of-hats', '7', undefined],
  ])
})

it('an option that the game of the instance does not have is not on the page', () => {
  const rows = useGameDraft(openedAs('One')).rows([
    { option: 'fov', value: '75', lines: [] },
  ])
  assert.deepEqual(rows.map((row) => row.f.id), ['fov'])
})

it('a draft holds what differs from the files, for one Profile', () => {
  const draft = useGameDraft(openedAs('One'))
  draft.put(options, 'window', 'Full screen')
  assert.equal(draft.dirty, true)
  assert.deepEqual(draft.rows(options)[0]?.note, 'Not applied yet')
  assert.equal(useGameDraft(openedAs('Two')).dirty, false)
  draft.put(options, 'window', 'In a window')
  assert.equal(draft.dirty, false)
})
