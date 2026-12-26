// SPDX-License-Identifier: GPL-3.0-only
import type { ModLine } from './mods'
import assert from 'node:assert/strict'
import { it } from 'node:test'
import { conflictsOf, groupsOf, unreadOverrides } from './mods'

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

interface Side { mod: string; kind: 'archive' | 'loose'; archive?: string }
const packed = (mod: string): Side => ({ mod, kind: 'archive', archive: `${mod}.bsa` })
const file = (rule: string, winner: Side, ...losers: Side[]): object => ({ path: 'a', rule, winner, losers })

it('a file in an archive names the archive, and says when its .override file wins', () => {
  const lines = conflictsOf({
    conflicts: [],
    archives: {
      conflicts: [
        file('archive-load-order', packed('Tall Walls'), packed('Better Roads')),
        file('archive-load-order', packed('Tall Walls'), packed('Better Roads'), {
          ...packed('Better Roads'),
          archive: 'More.bsa',
        }),
        file('override-file', packed('Better Roads'), packed('Tall Walls')),
        file('loose-over-archive', { mod: 'Paint', kind: 'loose' }, packed('Tall Walls')),
        file('archive-load-order', packed('Alone'), {
          ...packed('Alone'),
          archive: 'Alone too.bsa',
        }),
      ],
    },
  })
  assert.deepEqual(lines.get('Tall Walls'), [
    '2 files also in Better Roads (Better Roads.bsa). Tall Walls wins.',
    '1 file also in Better Roads (More.bsa). Tall Walls wins.',
    '1 file also in Better Roads (Better Roads.bsa). Better Roads wins through its .override file.',
    '1 file also in Paint (loose files). Paint wins.',
  ])
  assert.deepEqual(lines.get('Better Roads'), [
    '2 files also in Tall Walls (Tall Walls.bsa). Tall Walls wins.',
    '1 file also in Tall Walls (Tall Walls.bsa). Better Roads wins through its .override file.',
  ])
  assert.deepEqual(lines.get('Paint'), ['1 file also in Tall Walls (Tall Walls.bsa). Paint wins.'])
  assert.equal(lines.has('Alone'), false)
})

it('the archives are read from a report of their own, and the loose files are not counted twice', () => {
  const conflicts = [
    {
      path: 'a',
      winner: { mod: 'One' },
      losers: [
        { mod: 'Two' },
      ],
    },
  ]
  const whole = {
    conflicts,
    archives: {
      conflicts: [
        file('loose-over-archive', { mod: 'One', kind: 'loose' }, packed('Two')),
      ],
    },
  }
  assert.deepEqual(conflictsOf({ conflicts }).get('One'), ['1 file also in Two. One wins.'])
  assert.deepEqual(conflictsOf({ conflicts }, whole).get('One'), ['1 file also in Two. One wins.', '1 file also in Two (Two.bsa). One wins.'])
})

it('a Mod that wins through a file which the game does not read is named with the reason', () => {
  const conflicts = [
    file('override-file', packed('Better Roads'), packed('Tall Walls')),
    file('archive-load-order', packed('Tall Walls'), packed('Paint')),
  ]
  assert.equal(unreadOverrides({
    archives: { conflicts },
  }).size, 0)
  assert.deepEqual([
    ...unreadOverrides({
      archives: { conflicts, override_files_need: 'the plugin Made Up, which this Profile does not have' },
    }),
  ], [
    ['Better Roads', 'The original game reads .override files only with the plugin Made Up, which this Profile does not have.'],
  ])
})

it('a report of another shape says nothing', () => {
  for (const report of [
    null,
    'x',
    { archives: 'x' },
    {
      archives: {
        conflicts: [
          null,
          1,
          { winner: 'One' },
        ],
        override_files_need: 3,
      },
    },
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
    assert.equal(unreadOverrides(report).size, 0)
  }
})
