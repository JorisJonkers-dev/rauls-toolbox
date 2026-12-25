// SPDX-License-Identifier: GPL-3.0-only
import type { DesktopWire, Shell } from './desktop'
import assert from 'node:assert/strict'
import { it } from 'node:test'
import { desktopWire } from './desktop'
import { pagesOver } from './runs'
import { StartError } from './types'

type Send = (event: unknown) => void
/* a shell that keeps the calls; `answer` says what a command gives, and gets the channel of a start */
function wireTo(answer: (command: string, send: Send) => unknown): { wire: DesktopWire; calls: unknown[][] } {
  const calls: unknown[][] = []
  class Channel {
    onmessage: Send = () => {}
  }
  const shell: Shell = {
    Channel,
    invoke: async (command, { events, ...args } = {}) => {
      calls.push([command, args])
      return answer(command, (event) => {
        assert.ok(events instanceof Channel)
        events.onmessage(event)
      })
    },
  }
  return {
    wire: desktopWire(shell),
    calls,
  }
}
const STARTED = { event: 'started', job: 'doctor', changes: false }
const CANCELLED = {
  event: 'finished',
  result: { status: 'cancelled', exit_code: 4 },
}
const PLAN = {
  job: 'sort',
  request: {},
  changes: ['move a'],
  data: null,
  token: 't',
}

it('a run starts over the shell, gets the events of its own channel, and is cancelled by its id', async () => {
  const sends: Send[] = []
  const { wire, calls } = wireTo((command, send) => command === 'start'
    ? `run-${sends.push(send)}`
    : null)
  const pages = pagesOver(wire)
  const [doctor, logs] = [
    pages.useRun('doctor'),
    pages.useRun('logs'),
  ]
  await doctor.start({ fail_on: 'warning' })
  await logs.start({})
  sends[0]?.(STARTED)
  await doctor.cancel()
  sends[0]?.(CANCELLED)
  assert.equal(doctor.value.phase, 'cancelled')
  assert.equal(logs.value.phase, 'running')
  assert.deepEqual(calls, [
    [
      'start',
      {
        ask: {
          phase: 'run',
          job: 'doctor',
          request: { fail_on: 'warning' },
        },
      },
    ],
    [
      'start',
      {
        ask: { phase: 'run', job: 'logs', request: {} },
      },
    ],
    [
      'cancel',
      { run: 'run-1' },
    ],
  ])
  sends[1]?.(CANCELLED)
  assert.equal(wire.madeUp, false)
})

it('a plan goes back to the shell as it came, and a job without one gives null', async () => {
  const { wire, calls } = wireTo((command) => command === 'start'
    ? 'run-1'
    : null)
  assert.equal(await wire.plan('sort', { mode: 'keep' }, () => {}), 'run-1')
  await wire.apply(PLAN, () => {})
  assert.deepEqual(calls, [
    [
      'start',
      {
        ask: {
          phase: 'plan',
          job: 'sort',
          request: { mode: 'keep' },
        },
      },
    ],
    [
      'start',
      {
        ask: { phase: 'apply', plan: PLAN },
      },
    ],
  ])
  const none = wireTo(() => Promise.reject(Object.assign(new Error('x'), { kind: 'no_plan', message: '`doctor` has no plan' })))
  assert.equal(await none.wire.plan('doctor', {}, () => {}), null)
  await assert.rejects(none.wire.start('doctor', {}, () => {}), StartError)
})

it('what the runner refuses is a StartError, and what the shell cannot do is not', async () => {
  const refusing = (error: unknown): DesktopWire => wireTo(() => Promise.reject(error)).wire
  const request = refusing({ kind: 'request', message: 'no job `x` for the window' })
  await assert.rejects(request.start('x', {}, () => {}), (error) => error instanceof StartError && error.message.includes('`x`'))
  await assert.rejects(request.plan('x', {}, () => {}), StartError)
  for (const error of [
    { kind: 'unable', message: 'Raul is closing' },
    'Command start not allowed by ACL',
  ]) {
    await assert.rejects(refusing(error).start('doctor', {}, () => {}), (thrown) => !(thrown instanceof StartError) && thrown instanceof Error)
    await assert.rejects(refusing(error).describe(), /closing|allowed/)
  }
  await assert.rejects(wireTo(() => null).wire.start('doctor', {}, () => {}), /no id/)
})

it('there is no wire outside of the window', () => {
  assert.throws(() => desktopWire(), /only in the window/)
})
