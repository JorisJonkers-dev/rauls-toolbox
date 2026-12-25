// SPDX-License-Identifier: GPL-3.0-only
import assert from 'node:assert/strict'
import { it } from 'node:test'
import { filledParts, listOf, nameOf, same, whereOf } from './lists'

const NOTHING = { downloads: '/d', profile: 'Main', list: 'l' }
const INSTALLED = {
  ...NOTHING,
  by_hand: [],
  elsewhere: [],
  failed: [],
  first: [],
  left: [],
  missing: [],
  present: 0,
  remarks: [],
  sorted: false,
  unfinished: false,
  waiting: [],
  went_in: [],
}
const FETCHED = {
  ...NOTHING,
  by_hand: [],
  failed: [],
  got: [],
  opened: 0,
  there: [],
}

it('a run is about the list or the file that it was asked for', () => {
  assert.deepEqual(listOf({ list: 'a', instance: 'Main' }), { list: 'a' })
  assert.deepEqual(listOf({ file: '/tmp/b.toml', list: null }), { file: '/tmp/b.toml' })
  assert.equal(listOf(null), null)
  assert.equal(listOf({ instance: 'Main' }), null)
  assert.equal(same({ list: 'a' }, { file: 'a' }), false)
  assert.equal(nameOf({ file: 'C:\\lists\\b.toml' }), 'b.toml')
})

it('a mod whose archive did not come is said once, with what the player can do', () => {
  const parts = filledParts({
    fetched: {
      ...FETCHED,
      by_hand: [
        {
          id: 'a',
          name: 'A',
          why: 'no key',
          how: 'Take the main file',
          page: 'https://a.example',
        },
      ],
    },
    installed: {
      ...INSTALLED,
      missing: [
        { id: 'a', name: 'A', why: 'not there' },
        { id: 'b', name: 'B', why: 'not there' },
      ],
      waiting: [
        { id: 'c', name: 'C', why: 'the installer asks `X/Y`' },
      ],
    },
  })
  assert.deepEqual(parts.map((part) => [part.title, part.rows]), [
    [
      'You get these yourself',
      [
        {
          id: 'a',
          name: 'A',
          why: 'Take the main file',
          page: 'https://a.example',
        },
      ],
    ],
    [
      'Wait for your answers',
      [
        {
          id: 'c',
          name: 'C',
          why: 'The installer asks X/Y',
          answer: true,
        },
      ],
    ],
    [
      'Without an archive',
      [
        { id: 'b', name: 'B', why: 'Not there' },
      ],
    ],
  ])
})

it('the detail of a mod has only what the list says about it', () => {
  const mod = {
    id: 'a',
    name: 'A',
    choices: false,
    enabled: false,
    position: 1,
    why_off: 'B has it too',
    get: { how: 'tool' as const, maker: 'ttwright-rs' },
  }
  assert.deepEqual(whereOf(mod), [
    ['Where from', 'Raul makes it from your own files, with ttwright-rs'],
    ['Off in the list', 'B has it too'],
  ])
})
