// SPDX-License-Identifier: GPL-3.0-only
import type { Found } from './palette'
import assert from 'node:assert/strict'
import { it } from 'node:test'
import { find } from './palette'

function found(label: string, words = ''): Found {
  return {
    icon: 'mods',
    kind: 'Mod',
    label,
    words,
    run: () => undefined,
  }
}
const names = (all: Found[], text: string): string[] => find(all, text).map((one) => one.label)
const ALL = [
  found('Old Lamps'),
  found('Clamps'),
  found('Lamp Posts'),
  found('raul doctor', 'Looks for a lamp that is out'),
  found('Roads'),
]

it('the start of a name comes before the start of a word, the middle of one, and the other words', () => {
  assert.deepEqual(names(ALL, ' LAMP '), [
    'Lamp Posts',
    'Old Lamps',
    'Clamps',
    'raul doctor',
  ])
  assert.deepEqual(names(ALL, 'nothing like it'), [])
})

it('without a text the first ones are shown, and never more than fit', () => {
  assert.deepEqual(names(ALL, ''), ALL.map((one) => one.label))
  assert.equal(find(Array.from({ length: 40 }, (_, i) => found(`Mod ${i}`)), 'mod').length, 12)
})
