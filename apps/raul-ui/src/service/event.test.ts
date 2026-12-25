// SPDX-License-Identifier: GPL-3.0-only
import assert from 'node:assert/strict'
import { it } from 'node:test'
import { readEvent } from './event'

function failed(failure: unknown): unknown {
  return {
    event: 'finished',
    result: { status: 'failed', failure, exit_code: 2 },
  }
}

it('an event of a run is taken as it is', () => {
  const events = [
    { event: 'started', job: 'doctor', changes: false },
    {
      event: 'progress',
      label: 'Reading',
      done: 1,
      total: 0,
    },
    { event: 'part', text: 'a line', value: null },
    {
      event: 'finished',
      result: { status: 'cancelled', exit_code: 4 },
    },
    {
      event: 'finished',
      result: {
        status: 'completed',
        value: { n: 1 },
        text: '',
        exit_code: 0,
      },
    },
    failed({ kind: 'refused', summary: 'no' }),
    failed({
      kind: 'refused',
      summary: 'no',
      first: {
        job: 'profile_stage',
        request: { profile: 'A' },
      },
    }),
  ]
  for (const event of events) assert.deepEqual(readEvent(event), event)
})

it('an event that this build does not know, or that lacks something, is left out', () => {
  for (const event of [
    null,
    'started',
    {},
    { event: 'warning', text: 'new' },
    { event: 'started', job: 1, changes: false },
    { event: 'progress', label: 'Reading', done: '1' },
    { event: 'part', value: 1 },
  ]) {
    assert.equal(readEvent(event), null)
  }
})

it('an end that cannot be read still ends the run, as a fault of Raul', () => {
  for (const result of [
    undefined,
    { status: 'paused', exit_code: 0 },
    {
      status: 'planned',
      plan: {},
      text: '',
      exit_code: 0,
    },
    { status: 'completed', value: 1, exit_code: 0 },
    { status: 'cancelled' },
  ]) {
    const event = readEvent({ event: 'finished', result })
    assert.ok(event?.event === 'finished' && event.result.status === 'failed')
    assert.equal(event.result.failure.kind, 'internal')
    assert.match(event.result.failure.summary, /cannot read/)
  }
})

it('a failure whose first job cannot be read stands without it', () => {
  for (const first of [
    null,
    'profile_stage',
    { job: 'profile_stage' },
    { job: 1, request: {} },
    { job: 'profile_stage', request: 'A' },
    {
      job: 'profile_stage',
      request: {
        profile: { name: 'A' },
      },
    },
  ]) {
    assert.deepEqual(readEvent(failed({ kind: 'refused', summary: 'no', first })), failed({ kind: 'refused', summary: 'no' }))
  }
})

it('a failure of a new kind keeps its summary', () => {
  const event = readEvent(failed({ kind: 'busy', summary: 'The Instance is in use' }))
  assert.ok(event?.event === 'finished' && event.result.status === 'failed')
  assert.deepEqual(event.result, {
    status: 'failed',
    failure: { kind: 'internal', summary: 'The Instance is in use' },
    exit_code: 2,
  })
})
