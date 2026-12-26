// SPDX-License-Identifier: GPL-3.0-only
import assert from 'node:assert/strict'
import { it } from 'node:test'
import { standingsOf } from './standings'

const line = {
  id: 'made-up',
  name: 'Glow',
  place: 'game',
  files: [],
  more_files: 0,
  verdict: 'only-original',
  words: 'only with the original game',
  says: 'it draws over the picture. Where to set it in the engine: `glow`',
  to_do: 'to have it, play this Profile with it: `raul play --engine original`',
  expected: false,
  source: 'https://example.org/glow',
}
function only(more: object): ReturnType<typeof standingsOf>[number] | undefined {
  return standingsOf({
    nvengine: {
      mods: [
        {
          ...line,
          ...more,
        },
      ],
    },
  })[0]
}

it('a mod that needs the original game says why, and the command for it is left to the button', () => {
  assert.deepEqual(only({}), {
    name: 'Glow',
    mod: null,
    where: 'In the game folder',
    kind: 'warn',
    badge: 'Only with the original game',
    says: 'It draws over the picture. Where to set it in the engine: glow.',
    original: true,
    source: 'https://example.org/glow',
  })
})

it('what the player has to do beside that is said', () => {
  assert.equal(only({ verdict: 'built-in', says: 'the engine does it', to_do: 'keep that setting on' })?.says, 'The engine does it. Keep that setting on.')
})

it('the place is said when it is not the mod of that name, and what nobody has tried is marked', () => {
  const found = only({
    mod: 'Glow',
    place: 'mod',
    verdict: 'works-in-part',
    words: 'works in part',
    expected: true,
  })
  assert.deepEqual([found?.where, found?.badge, found?.kind], ['', 'Works in part, expected', 'info'])
  assert.equal(only({ mod: 'My pack', place: 'mod' })?.where, 'In My pack')
  assert.equal(only({ place: 'overwrite' })?.where, 'In Overwrite')
})

it('a report without that engine, or of another shape, says nothing, and only an address of the web is a link', () => {
  for (const report of [
    null,
    {},
    { nvengine: null },
    {
      nvengine: { mods: 'x' },
    },
    {
      nvengine: {
        mods: [
          null,
          1,
          { name: 'x' },
        ],
      },
    },
  ]) assert.deepEqual(standingsOf(report), [])
  assert.equal(only({ source: 'javascript:alert(1)' })?.source, null)
  assert.equal(only({ verdict: 'something new' })?.kind, 'off')
})
