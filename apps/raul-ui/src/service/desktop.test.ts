// SPDX-License-Identifier: GPL-3.0-only
import type { DesktopWire, Shell } from './desktop'
import assert from 'node:assert/strict'
import { text } from 'node:stream/consumers'
import { it } from 'node:test'
import { getHeapSnapshot } from 'node:v8'
import { desktopWire } from './desktop'
import { mockWire } from './mock'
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

/* a text and the same backwards, so that a test can look for one of which it holds only the other */
const turned = (x: string): string => Array.from(x).reverse().join('')
const SAVED = {
  event: 'finished',
  result: {
    status: 'completed',
    value: { used: 'keyring' },
    text: 'the key is saved in the keyring of the system',
    exit_code: 0,
  },
}

it('the key of Nexus Mods goes beside every request, and its run says how it went', async () => {
  let send: Send = () => {}
  const { wire, calls } = wireTo((_, on) => {
    send = on
    return 'run-1'
  })
  const { saveNexusKey, useRun, changes } = pagesOver(wire)
  const run = useRun('account_nexus_key_set')
  assert.equal(await saveNexusKey?.('made-up-key'), true)
  assert.deepEqual(calls, [
    [
      'save_nexus_key',
      { key: 'made-up-key' },
    ],
  ])
  assert.equal(await saveNexusKey?.('another'), false, 'one is being saved')
  send({ event: 'started', job: 'account_nexus_key_set', changes: true })
  assert.deepEqual(run.value.request, {})
  send(SAVED)
  assert.equal(run.value.value?.used, 'keyring')
  assert.equal(changes.value, 1, 'what was read about the account is old')
  assert.ok(!JSON.stringify(run.value).includes('made-up-key'))
})

it('a key that is not taken is not repeated by the page', async () => {
  const { wire } = wireTo(() => Promise.reject(Object.assign(new Error('x'), { kind: 'unable', message: 'Raul is closing' })))
  const { saveNexusKey, useRun } = pagesOver(wire)
  await saveNexusKey?.('made-up-key')
  const { value } = useRun('account_nexus_key_set')
  assert.equal(value.failure?.summary, 'Raul is closing')
  assert.ok(!JSON.stringify(value).includes('made-up-key'))
})

it('the page holds the key no longer than the call', async () => {
  const ends: Send[] = []
  const lengths: number[] = []
  class Channel {
    onmessage: Send = () => {}
  }
  const wire = desktopWire({
    Channel,
    invoke: async (_, { key, events } = {}) => {
      lengths.push(String(key).length)
      assert.ok(events instanceof Channel)
      ends.push((event) => events.onmessage(event))
      return 'run-1'
    },
  })
  const pages = pagesOver(wire)
  const first = `yek-${Math.random()}`
  const kept = turned(`dloh-${Math.random()}`)
  await pages.saveNexusKey?.(turned(first))
  assert.deepEqual(lengths, [first.length])
  assert.equal(pages.useRun('account_nexus_key_set').value.phase, 'running')
  const memory = await text(getHeapSnapshot())
  assert.ok(memory.includes(kept), 'what is held is found')
  assert.ok(!memory.includes(turned(first)))
  ends[0]?.(SAVED)
  assert.equal(pages.useRun('account_nexus_key_set').value.phase, 'completed')
})

it('what is typed for a store goes to its run and into nothing that the page has', async () => {
  let send: Send = () => {}
  const { wire, calls } = wireTo((command, on) => {
    if (command === 'answer') return null
    send = on
    return 'run-7'
  })
  const { signIn, useRun } = pagesOver(wire)
  const request = { steam: true, gog: false, password: true }
  assert.equal(await signIn?.start(request), true)
  send({
    event: 'part',
    text: 'Its password',
    value: {
      step: 'password',
      says: 'Its password',
      asks: true,
      hidden: true,
    },
  })
  await signIn?.answer('made-up password')
  assert.deepEqual(calls, [
    [
      'sign_in',
      { request },
    ],
    [
      'answer',
      { run: 'run-7', text: 'made-up password' },
    ],
  ])
  const run = useRun('account_login')
  assert.equal(run.value.parts.length, 1)
  assert.ok(!JSON.stringify(run.value).includes('made-up password'))
  send(CANCELLED)
  assert.equal(run.value.phase, 'cancelled')
})

it('the page holds a password no longer than the call', async () => {
  const lengths: number[] = []
  class Channel {
    onmessage: Send = () => {}
  }
  const pages = pagesOver(desktopWire({
    Channel,
    invoke: async (command, { text: given } = {}) => {
      if (command === 'answer') lengths.push(String(given).length)
      return 'run-1'
    },
  }))
  const first = `drowssap-${Math.random()}`
  await pages.signIn?.start({ steam: true, gog: false, password: true })
  await pages.signIn?.answer(turned(first))
  assert.deepEqual(lengths, [first.length])
  const memory = await text(getHeapSnapshot())
  assert.ok(!memory.includes(turned(first)))
  assert.equal(pages.useRun('account_login').value.phase, 'running')
})

it('a folder is chosen in the dialog of the system, and none is chosen when it is closed', async () => {
  const answers = ['/games/made up', null, 4]
  const { wire, calls } = wireTo(() => answers.shift())
  const { chooseFolder } = pagesOver(wire)
  assert.equal(await chooseFolder?.(), '/games/made up')
  assert.equal(await chooseFolder?.(), null)
  await assert.rejects(async () => chooseFolder?.(), /no folder/)
  assert.deepEqual(calls[0], ['choose_folder', {}])
})

it('a dialog that does not open says why', async () => {
  const { wire } = wireTo(() => Promise.reject(Object.assign(new Error('x'), { kind: 'unable', message: 'one is open already' })))
  await assert.rejects(async () => pagesOver(wire).chooseFolder?.(), /one is open already/)
})

it('nobody types a key or a password into the demo', () => {
  const pages = pagesOver(mockWire())
  assert.equal(pages.saveNexusKey, null)
  assert.equal(pages.signIn, null)
})

it('there is no wire outside of the window', () => {
  assert.throws(() => desktopWire(), /only in the window/)
})
