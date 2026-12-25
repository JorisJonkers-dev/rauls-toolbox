// SPDX-License-Identifier: GPL-3.0-only
import type { Draft } from './setup'
import assert from 'node:assert/strict'
import { it } from 'node:test'
import { isFirst, requestOf, takesFolder } from './setup'

const DRAFT: Draft = {
  game: '/games/New Vegas',
  place: 'listed',
  name: '',
  folder: '',
  from: 'empty',
  mo2: '/old/mo2',
  profile: '',
  engine: 'nv-rs',
  pack: '',
  fallout3: '/games/Fallout 3',
}
function jobs(...names: string[]): Parameters<typeof takesFolder>[0] {
  return {
    jobs: [
      {
        name: 'setup',
        path: ['setup'],
        summary: '',
        help: '',
        changes: true,
        params: names.map((name) => ({
          name,
          long: name,
          kind: 'path' as const,
          repeated: false,
          required: false,
          help: '',
          default: null,
        })),
      },
    ],

  }
}

it('only what was chosen is asked for', () => {
  assert.deepEqual(requestOf(DRAFT, 'default'), { game: '/games/New Vegas', engine: 'nv-rs', instance: 'default' })
  assert.deepEqual(requestOf({
    ...DRAFT,
    place: 'new',
    name: ' Main ',
    folder: '/instances/main',
    from: 'mo2',
    profile: 'Default',
    pack: '/downloads/ttw.mpi',
  }, 'default'), {
    game: '/games/New Vegas',
    engine: 'nv-rs',
    instance: 'Main',
    folder: '/instances/main',
    mo2: '/old/mo2',
    profile: 'Default',
    package: '/downloads/ttw.mpi',
    fallout3: '/games/Fallout 3',
  })
})

it('whether a folder can be named is read from what the job takes', () => {
  assert.equal(takesFolder(null), false)
  assert.equal(takesFolder(jobs('game', 'instance')), false)
  assert.equal(takesFolder(jobs('game', 'folder')), true)
})

it('the window opens with the setup only when there is no instance, or one that was never made', () => {
  assert.equal(isFirst({ instance: null, instances: [], profiles: [] }), true)
  assert.equal(isFirst({
    instance: 'main',
    instances: ['main'],
    profiles: [],
  }), true)
  assert.equal(isFirst({
    instance: null,
    instances: ['main', 'other'],
    profiles: [],
  }), false, 'several, and none is chosen')
  assert.equal(isFirst({
    instance: 'main',
    instances: ['main'],
    profiles: ['Default'],
  }), false)
})
