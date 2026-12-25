// SPDX-License-Identifier: GPL-3.0-only
/* What the pages know, asked once and again after a change (parts/reads.ts). */
import type { UseRead } from '../../parts/reads'
import type { Pages } from '../runs'
import type { JobEvent, Wire } from '../types'
import assert from 'node:assert/strict'
import { it } from 'node:test'
import { effectScope, nextTick, ref } from 'vue'
import { readsOver } from '../../parts/reads'
import { pagesOver } from '../runs'

const turn = (): Promise<void> => new Promise((ready) => setImmediate(ready))
interface Started { job: string; request: Record<string, unknown>; on: (event: JobEvent<unknown>) => void; cancelled: boolean }
interface Fake { runs: Started[]; pages: Pages; useRead: UseRead; done: (nth: number, value: unknown) => Promise<void> }
/* a window over a wire that keeps each run open until the test ends it */
function fake(): Fake {
  const runs: Started[] = []
  const wire: Wire = {
    madeUp: true,
    describe: async () => null,
    start: async (job, request, on) => String(runs.push({ job, request, on, cancelled: false }) - 1),
    plan: async () => null,
    apply: async () => '',
    cancel: async (id) => {
      const run = runs[Number(id)]
      if (run) run.cancelled = true
    },
  }
  const pages = pagesOver(wire)
  const done = async (nth: number, value: unknown): Promise<void> => {
    runs[nth]?.on({ event: 'started', job: 'doctor', changes: false })
    runs[nth]?.on({
      event: 'finished',
      result: {
        status: 'completed',
        value,
        text: '',
        exit_code: 0,
      },
    })
    await turn()
  }
  return {
    runs,
    pages,
    useRead: readsOver(pages),
    done,
  }
}
async function change(pages: Pages, runs: Started[]): Promise<void> {
  const run = pages.newRun('profile_select')
  void run.start({ name: 'One' })
  await turn()
  const wire = runs.at(-1)
  wire?.on({ event: 'started', job: 'profile_select', changes: true })
  wire?.on({
    event: 'finished',
    result: {
      status: 'completed',
      value: null,
      text: '',
      exit_code: 0,
    },
  })
  await run.ended()
  await nextTick()
}

it('two pages that ask the same get one answer, and a change asks it again', async () => {
  const { runs, pages, useRead, done } = fake()
  const scope = effectScope()
  const [one, two] = scope.run(() => [
    useRead('profile_list', () => ({ instance: 'A' })),
    useRead('profile_list', () => ({ instance: 'A' })),
  ]) ?? []
  await turn()
  assert.equal(runs.length, 1)
  assert.equal(one?.busy, true)
  await done(0, 'first')
  assert.deepEqual([one?.value, two?.value], ['first', 'first'])
  await change(pages, runs)
  await turn()
  assert.deepEqual(runs.map((run) => run.job), ['profile_list', 'profile_select', 'profile_list'])
  assert.equal(two?.value, 'first', 'the old answer stays until the new one is there')
  await done(2, 'second')
  assert.equal(two?.value, 'second')
  scope.stop()
  await change(pages, runs)
  await turn()
  assert.equal(runs.length, 4, 'nobody shows it, so nobody asks')
})

it('another request is another question, and an answer that is known is there at once', async () => {
  const { runs, useRead, done } = fake()
  const instance = ref<string | null>(null)
  const scope = effectScope()
  const read = scope.run(() => useRead('profile_list', () => instance.value === null
    ? null
    : { instance: instance.value }))
  await turn()
  assert.equal(runs.length, 0, 'it is not known yet what to ask')
  instance.value = 'A'
  await turn()
  await done(0, 'of A')
  instance.value = 'B'
  await turn()
  assert.equal(read?.value, null)
  instance.value = 'A'
  await turn()
  assert.equal(read?.value, 'of A')
  assert.equal(runs.length, 2)
  scope.stop()
})

it('a failure is told in the words of the job, and can be asked again', async () => {
  const { runs, useRead, done } = fake()
  const scope = effectScope()
  const read = scope.run(() => useRead('profile_list', () => ({})))
  await turn()
  runs[0]?.on({
    event: 'finished',
    result: {
      status: 'failed',
      failure: {
        kind: 'refused',
        summary: 'no `Instance`',
        first: { job: 'instance_init', request: {} },
      },
      exit_code: 2,
    },
  })
  await turn()
  assert.equal(read?.first?.job, 'instance_init')
  assert.deepEqual([read?.value, read?.error, read?.busy], [null, 'no Instance', false])
  read?.again()
  await turn()
  await done(1, 'now')
  assert.deepEqual([read?.value, read?.error, read?.first], ['now', '', null])
  scope.stop()
})
