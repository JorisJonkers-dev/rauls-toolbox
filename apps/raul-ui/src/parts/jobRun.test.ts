// SPDX-License-Identifier: GPL-3.0-only
import type { RunState } from '../service'
import assert from 'node:assert/strict'
import { test } from 'node:test'
import { barOf, endOf } from './jobRun'

const RUNNING: RunState<unknown> = {
  phase: 'running',
  request: null,
  unanswered: false,
  progress: null,
  parts: [],
  dropped: 0,
  value: null,
  text: '',
  exitCode: null,
  failure: null,
  plan: null,
  endedAt: null,
}

test('the bar counts when the total is known, and only moves when it is not', () => {
  assert.equal(barOf(RUNNING).ind, true)
  assert.equal(barOf(RUNNING).left, 'Starting')
  assert.equal(barOf({
    ...RUNNING,
    parts: [
      { text: 'a line', value: 1 },
    ],
  }).left, 'Running')
  assert.equal(barOf({
    ...RUNNING,
    progress: { label: 'Reading', done: 2, total: 0 },
  }).left, 'Reading')
  const bar = barOf({
    ...RUNNING,
    progress: { label: 'Reading', done: 2, total: 5 },
  })
  assert.deepEqual([bar.segs, bar.total, bar.right], [
    [
      ['ok', 2],
    ],
    5,
    '2 of 5',
  ])
})

test('the end of a run is told by its result and its exit code', () => {
  const kind = (over: Partial<RunState<unknown>>): string | undefined => endOf({
    ...RUNNING,
    ...over,
  })?.kind
  assert.equal(kind({}), undefined)
  assert.equal(kind({ phase: 'stopping' }), undefined)
  assert.equal(kind({ phase: 'completed', exitCode: 0 }), 'ok')
  assert.equal(kind({ phase: 'completed', exitCode: 1 }), 'warn')
  assert.equal(kind({ phase: 'completed', exitCode: 3 }), 'err')
  assert.equal(kind({ phase: 'cancelled', exitCode: 4 }), 'info')
  assert.deepEqual(
    endOf({
      ...RUNNING,
      phase: 'failed',
      failure: { kind: 'refused', summary: 'no such Instance' },
    }),
    {
      kind: 'err',
      title: 'Refused, nothing was changed',
      why: 'no such Instance',
      text: 'Refused, nothing was changed: no such Instance',
    },
  )
})
