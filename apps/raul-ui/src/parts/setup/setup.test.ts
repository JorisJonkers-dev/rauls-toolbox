// SPDX-License-Identifier: GPL-3.0-only
import type { Draft } from './setup'
import assert from 'node:assert/strict'
import { it } from 'node:test'
import { isFirst, requestOf, stepsOf } from './setup'

const DRAFT: Draft = {
  game: '/games/New Vegas',
  plays: 'new-vegas',
  place: 'listed',
  name: '',
  folder: '',
  offered: '/games/raul-main',
  from: 'empty',
  mo2: '/old/mo2',
  profile: '',
  engine: 'nv-rs',
  pack: '',
  fallout3: '/games/Fallout 3',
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

it('a copy of Fallout 3 is played with its own engine, and nothing is asked of Tale of Two Wastelands', () => {
  const chosen: Draft = {
    ...DRAFT,
    game: '/games/Fallout 3',
    plays: 'fallout3',
    pack: '/downloads/ttw.mpi',
  }
  assert.deepEqual(requestOf(chosen, 'default'), { game: '/games/Fallout 3', engine: 'original', instance: 'default' })
  const left = stepsOf(DRAFT).filter((one) => !stepsOf(chosen).includes(one))
  assert.deepEqual(left.map(([id]) => id), ['ttw'])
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
