// SPDX-License-Identifier: GPL-3.0-only
import type { ModLine } from './mods'
import assert from 'node:assert/strict'
import { it } from 'node:test'
import { conflictsOf, groupsOf } from './mods'

function line(name: string, group: string | null = null): ModLine {
  return {
    name,
    group,
    kind: name.endsWith('_separator')
      ? 'separator'
      : 'mod',
    state: 'enabled',
    installed: true,
    generated: false,
    position: 1,
    categories: [],
  }
}

it('a separator closes the group above it, and what is below the last one is in no group', () => {
  const groups = groupsOf([
    line('One', 'Looks'),
    line('Looks_separator', 'Looks'),
    line('Empty_separator', 'Empty'),
    line('Two'),
  ])
  assert.deepEqual(groups.map((one) => [
    one.label,
    one.end,
    one.mods.map((mod) => mod.name),
  ]), [
    [
      'Looks',
      'Looks_separator',
      ['One'],
    ],
    ['Empty', 'Empty_separator', []],
    [
      null,
      null,
      ['Two'],
    ],
  ])
  assert.deepEqual(groupsOf([]).map((one) => one.label), [null])
  assert.deepEqual(groupsOf([
    line('One', 'Looks'),
    line('Looks_separator', 'Looks'),
  ]).map((one) => one.label), ['Looks'])
})

it('the conflicts are told for the winner and for each loser', () => {
  const lines = conflictsOf({
    conflicts: [
      {
        path: 'a',
        winner: { mod: 'One' },
        losers: [
          { mod: 'Two' },
          { mod: 'Two' },
        ],
      },
      {
        path: 'b',
        winner: { mod: 'One' },
        losers: [
          { mod: 'Two' },
          { mod: 'Three' },
        ],
      },
    ],
  })
  assert.deepEqual(lines.get('One'), ['2 files also in Two. One wins.', '1 file also in Three. One wins.'])
  assert.deepEqual(lines.get('Three'), ['1 file also in One. One wins.'])
})

it('a report of another shape says nothing', () => {
  for (const report of [
    null,
    'x',
    { conflicts: 3 },
    {
      conflicts: [
        null,
        1,
        { winner: 'One' },
        {
          winner: { mod: 1 },
          losers: [],
        },
      ],
    },
  ]) {
    assert.equal(conflictsOf(report).size, 0)
  }
})
