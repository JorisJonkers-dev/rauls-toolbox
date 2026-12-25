// SPDX-License-Identifier: GPL-3.0-only
import type { Pages } from './runs'
import type { Wire } from './types'
import assert from 'node:assert/strict'
import { it, mock } from 'node:test'
import { ANSWER_WITHIN, connect, isMadeUp, KEPT_PARTS, pagesOver, useRun } from './runs'
import { StartError } from './types'

/* a wire that does what the test says: it keeps the calls and the listener of each run */
function fake(over: Partial<Wire> = {}): Pages & { emit: (event: unknown, run?: number) => void; calls: unknown[][] } {
  const calls: unknown[][] = []
  const listeners: ((event: unknown) => void)[] = []
  const pages = pagesOver({
    madeUp: true,
    describe: async () => ({ jobs: [] }),
    start: async (job, request, listen) => {
      calls.push(['start', job, request])
      return `r${listeners.push(listen)}`
    },
    plan: async (job, request, listen) => {
      calls.push(['plan', job, request])
      return `r${listeners.push(listen)}`
    },
    apply: async (plan, listen) => {
      calls.push(['apply', plan])
      return `r${listeners.push(listen)}`
    },
    cancel: async (id) => {
      calls.push(['cancel', id])
    },
    ...over,
  })
  return {
    ...pages,
    emit: (event, run) => listeners.at(run ?? -1)?.(event),
    calls,
  }
}
const CANCELLED = {
  event: 'finished',
  result: { status: 'cancelled', exit_code: 4 },
}
function step(label: string): unknown {
  return {
    event: 'progress',
    label,
    done: 1,
    total: 2,
  }
}
const COMPLETED = {
  event: 'finished',
  result: {
    status: 'completed',
    value: { n: 3 },
    text: 'n is 3',
    exit_code: 1,
  },
} as const

it('a run goes from idle to completed and shows progress on the way', async () => {
  const { emit, calls, useRun } = fake()
  const run = useRun('doctor')
  assert.equal(run.value.phase, 'idle')
  await run.start({ fail_on: 'warning' })
  assert.deepEqual(calls, [
    [
      'start',
      'doctor',
      { fail_on: 'warning' },
    ],
  ])
  emit({ event: 'started', job: 'doctor', changes: false })
  emit({
    event: 'progress',
    label: 'Reading',
    done: 1,
    total: 4,
  })
  assert.equal(run.value.phase, 'running')
  assert.deepEqual(run.value.progress, { label: 'Reading', done: 1, total: 4 })
  emit(COMPLETED)
  assert.equal(run.value.phase, 'completed')
  assert.deepEqual(run.value.value, { n: 3 })
  assert.equal(run.value.text, 'n is 3')
  assert.equal(run.value.exitCode, 1)
  assert.equal(run.value.progress, null)
  assert.ok(run.value.endedAt)
})

const PLAN = {
  job: 'profile_delete',
  request: { name: 'Old' },
  changes: ['move the Profile `Old` to the trash'],
  data: { kept: 14 },
  token: 'f00',
}
const PLANNED = {
  event: 'finished',
  result: {
    status: 'planned',
    plan: PLAN,
    text: 'one change',
    exit_code: 0,
  },
}
it('a plan comes back as it was given, and only a run that changes something makes what was read old', async () => {
  const { emit, calls, changes, newRun, useRun } = fake()
  const planning = newRun('profile_delete')
  assert.notEqual(planning, newRun('profile_delete'))
  await planning.plan({ name: 'Old' })
  emit({ event: 'started', job: 'profile_delete', changes: true })
  const ended = planning.ended()
  emit(PLANNED)
  const { phase, plan } = await ended
  assert.equal(phase, 'planned')
  assert.deepEqual(plan, PLAN)
  assert.equal(changes.value, 0)
  const run = useRun('profile_delete')
  assert.ok(plan)
  await run.apply(plan)
  assert.deepEqual(calls.at(-1), ['apply', PLAN])
  emit({ event: 'started', job: 'profile_delete', changes: true })
  emit(COMPLETED)
  assert.equal((await run.ended()).phase, 'completed')
  assert.equal(changes.value, 1)
  const reading = newRun('doctor')
  await reading.start({})
  emit({ event: 'started', job: 'doctor', changes: false })
  emit(COMPLETED)
  assert.equal(changes.value, 1)
})

it('a job without a plan is planned at once, with nothing to show', async () => {
  const { newRun } = fake({
    plan: async () => null,
  })
  const run = newRun('tools_run')
  await run.plan({ tool: 'one' })
  const { phase, plan } = await run.ended()
  assert.deepEqual([phase, plan], ['planned', null])
})

it('every page gets the same run of a job', () => {
  const { useRun } = fake()
  assert.equal(useRun('doctor'), useRun('doctor'))
})

it('a job that runs is not started again, and one that ended starts clean', async () => {
  const { emit, calls, useRun } = fake()
  const run = useRun('verify')
  assert.equal(await run.start({}), true)
  assert.equal(await run.start({}), false)
  assert.equal(calls.length, 1)
  emit({
    event: 'finished',
    result: {
      status: 'failed',
      failure: { kind: 'refused', summary: 'no' },
      exit_code: 2,
    },
  })
  assert.equal(run.value.failure?.summary, 'no')
  await run.start({})
  assert.equal(calls.length, 2)
  assert.equal(run.value.failure, null)
  assert.equal(run.value.exitCode, null)
})

it('the parts are kept in order, and only the newest of very many', async () => {
  const { emit, useRun } = fake()
  const run = useRun('logs')
  await run.start({ follow: true })
  for (let n = 0; n < KEPT_PARTS + 2; n++) emit({ event: 'part', text: `line ${n}`, value: n })
  assert.equal(run.value.parts.length, KEPT_PARTS)
  assert.equal(run.value.parts[0]?.text, 'line 2')
  assert.equal(run.value.dropped, 2)
})

it('a cancel says stopping until the job has stopped', async () => {
  const { emit, calls, useRun } = fake()
  const run = useRun('logs')
  await run.cancel()
  await run.start({})
  await run.cancel()
  assert.equal(run.value.phase, 'stopping')
  assert.deepEqual(calls.slice(1), [
    ['cancel', 'r1'],
  ])
  emit(step('Last step'))
  assert.equal(run.value.phase, 'stopping')
  emit(CANCELLED)
  assert.equal(run.value.phase, 'cancelled')
})

it('a cancel without an answer says so, and can be sent again', async () => {
  mock.timers.enable({
    apis: ['setTimeout'],
  })
  try {
    const { emit, calls, useRun } = fake()
    const run = useRun('logs')
    await run.start({})
    await run.cancel()
    mock.timers.tick(ANSWER_WITHIN - 1)
    assert.equal(run.value.unanswered, false)
    /* a job that goes on and on, such as a log that is followed, has not answered the cancel */
    emit(step('Next step'))
    mock.timers.tick(1)
    assert.equal(run.value.unanswered, true)
    emit(step('Next step'))
    assert.equal(run.value.unanswered, true)
    assert.equal(run.value.phase, 'stopping')
    await run.cancel()
    assert.equal(run.value.unanswered, false)
    assert.equal(calls.filter(([what]) => what === 'cancel').length, 2)
    mock.timers.tick(ANSWER_WITHIN)
    assert.equal(run.value.unanswered, true)
    emit(CANCELLED)
    assert.equal(run.value.unanswered, false)
    assert.equal(run.value.phase, 'cancelled')
  } finally {
    mock.timers.reset()
  }
})

it('a wire that never gives the run an id does not lock the page without a word', async () => {
  mock.timers.enable({
    apis: ['setTimeout'],
  })
  try {
    const { useRun } = fake({
      start: () => new Promise(() => {}),
    })
    const run = useRun('logs')
    void run.start({})
    await run.cancel()
    mock.timers.tick(ANSWER_WITHIN)
    assert.equal(run.value.unanswered, true)
  } finally {
    mock.timers.reset()
  }
})

it('what an old run still says does not touch the new one', async () => {
  const ids: ((id: string) => void)[] = []
  const listeners: ((event: unknown) => void)[] = []
  const cancelled: string[] = []
  const { useRun } = fake({
    start: (_job, _request, on) => new Promise((done) => {
      listeners.push(on)
      ids.push(done)
    }),
    cancel: async (id) => {
      cancelled.push(id)
    },
  })
  const run = useRun('logs')
  const first = run.start({})
  listeners[0]?.(CANCELLED)
  const second = run.start({})
  ids[1]?.('new')
  await second
  /* the first run gets its id only now, and its wire repeats itself */
  ids[0]?.('old')
  await first
  listeners[0]?.({ event: 'part', text: 'old', value: 1 })
  listeners[0]?.(CANCELLED)
  assert.equal(run.value.phase, 'running')
  assert.deepEqual(run.value.parts, [])
  await run.cancel()
  assert.deepEqual(cancelled, ['new'])
  listeners[1]?.(CANCELLED)
})

it('an old run that fails to start late does not fail the new one', async () => {
  const fails: ((error: Error) => void)[] = []
  const listeners: ((event: unknown) => void)[] = []
  const { useRun } = fake({
    start: (_job, _request, on) => new Promise((_, fail) => {
      listeners.push(on)
      fails.push(fail)
    }),
  })
  const run = useRun('logs')
  const first = run.start({})
  listeners[0]?.(CANCELLED)
  void run.start({})
  fails[0]?.(new Error('gone'))
  await first
  assert.equal(run.value.phase, 'running')
})

it('nothing comes after the end, and an unknown event changes nothing', async () => {
  const { emit, useRun } = fake()
  const run = useRun('logs')
  await run.start({})
  const before = run.value
  emit({ event: 'warning', text: 'from a newer Raul' })
  assert.equal(run.value, before)
  emit(COMPLETED)
  const end = run.value
  emit(step('Too late'))
  emit(CANCELLED)
  assert.equal(run.value, end)
})

it('a cancel before the run has an id reaches it as soon as it has one', async () => {
  const cancelled: string[] = []
  let begin = (_: string): void => {}
  let say = (_: unknown): void => {}
  const { useRun } = fake({
    start: (_job, _request, on) => new Promise((done) => {
      begin = done
      say = on
    }),
    cancel: async (id) => {
      cancelled.push(id)
    },
  })
  const run = useRun('logs')
  const started = run.start({})
  await run.cancel()
  assert.deepEqual(cancelled, [])
  begin('late')
  await started
  assert.deepEqual(cancelled, ['late'])
  say(CANCELLED)
})

it('a cancel that does not arrive says so, and the job goes on', async () => {
  const { emit, useRun } = fake({
    cancel: async () => {
      throw new Error('gone')
    },
  })
  const run = useRun('logs')
  await run.start({})
  await run.cancel()
  assert.equal(run.value.phase, 'running')
  assert.equal(run.value.unanswered, true)
  /* a step of the job is no answer to it */
  emit(step('Next step'))
  assert.equal(run.value.unanswered, true)
  emit(COMPLETED)
  assert.equal(run.value.unanswered, false)
})

it('a run that does not start is a failed one that says why', async () => {
  for (const [error, kind] of [
    [
      new StartError('no such job'),
      'invalid',
    ],
    [
      new Error('the shell is gone'),
      'internal',
    ],
  ] as const) {
    const { useRun } = fake({
      start: async () => {
        throw error
      },
    })
    const run = useRun('doctor')
    assert.equal(await run.start({}), true)
    assert.equal(run.value.phase, 'failed')
    assert.deepEqual(run.value.failure, { kind, summary: error.message })
  }
})

it('the jobs are asked for once, and again after a failure', async () => {
  let asked = 0
  const { useJobs } = fake({
    describe: async () => ({
      jobs: ++asked === 1
        ? 'none'
        : [],
    }),
  })
  const jobs = useJobs()
  useJobs()
  assert.deepEqual([jobs.value, asked], [null, 1])
  await new Promise(setImmediate)
  assert.match(jobs.value?.error ?? '', /jobs is not a list/)
  useJobs()
  await new Promise(setImmediate)
  assert.equal(jobs.value?.error, null)
  useJobs()
  assert.equal(asked, 2)
})

it('jobs that cannot be read are told, next to the ones that can', async () => {
  const { useJobs } = fake({
    describe: async () => ({
      jobs: [
        {
          name: 'odd',
          faces: ['window'],
        },
      ],
    }),
  })
  useJobs()
  await new Promise(setImmediate)
  assert.equal(useJobs().value?.error, null)
  assert.equal(useJobs().value?.unread.length, 1)
})

it('a wire is connected once, before the first page', () => {
  const wire: Wire = {
    madeUp: false,
    describe: async () => null,
    start: async () => '',
    plan: async () => null,
    apply: async () => '',
    cancel: async () => {},
  }
  assert.throws(() => useRun('doctor'), /no service/)
  connect(wire)
  assert.equal(isMadeUp(), false)
  assert.equal(useRun('doctor').value.phase, 'idle')
  assert.throws(() => connect(wire), /connected already/)
})
