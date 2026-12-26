// SPDX-License-Identifier: GPL-3.0-only
import assert from 'node:assert/strict'
import { it } from 'node:test'
import { pagesOver } from '../service'
import { askedNow, checkStores } from './stores'

function step(name: string, more: object = {}): { value: unknown } {
  return {
    value: {
      step: name,
      says: `says ${name}`,
      address: null,
      rows: [],
      asks: true,
      hidden: false,
      ...more,
    },
  }
}

it('the last question counts, and after a wrong answer the same one is asked again', () => {
  assert.deepEqual(askedNow([]), { asked: null, wrong: '' })
  assert.deepEqual(askedNow([
    { value: null },
    { value: 'text' },
    {
      value: { step: 1 },
    },
  ]), { asked: null, wrong: '' })
  const parts = [
    step('name'),
    step('password', { hidden: true }),
  ]
  assert.equal(askedNow(parts).asked?.step, 'password')
  assert.equal(askedNow(parts).asked?.hidden, true)
  const wrong = askedNow([
    ...parts,
    step('code'),
    step('again'),
  ])
  assert.equal(wrong.asked?.step, 'code')
  assert.equal(wrong.wrong, 'says again')
  const code = askedNow([
    step('scan', {
      asks: false,
      rows: ['\u2588', 4],
      address: 'https://example.test/q',
    }),
  ]).asked
  assert.deepEqual(code?.rows, ['\u2588'])
  assert.equal(code?.address, 'https://example.test/q')
})

/* a Raul with this answer to `account_status`; it gives the jobs that were started, and what was told */
async function opened(status: object): Promise<{ jobs: string[]; told: string[] }> {
  const jobs: string[] = []
  const told: string[] = []
  const pages = pagesOver({
    madeUp: false,
    describe: () => Promise.resolve({}),
    plan: () => Promise.resolve(null),
    apply: () => Promise.resolve(''),
    cancel: () => Promise.resolve(),
    start: (job, _, on) => {
      jobs.push(job)
      const value = job === 'account_status'
        ? status
        : { ...status, notice: 'The engine starts it until 2027-02-14' }
      on({
        event: 'finished',
        result: {
          status: 'completed',
          value,
          text: '',
          exit_code: 0,
        },
      })
      return Promise.resolve('run-1')
    },
  })
  await checkStores(pages, (text) => told.push(text))
  return { jobs, told }
}

it('the window asks the stores again only when it is time or a new copy is there', async () => {
  const steam = { store: 'steam', signed_in: true }
  const good = {
    instance: 'main',
    needs: ['new-vegas'],
    valid_until: 1_802_592_000,
  }
  const fresh = {
    instance: 'new',
    needs: ['new-vegas'],
    why: 'x',
  }
  const young = await opened({
    stores: [steam],
    instances: [good],
    due: false,
  })
  assert.deepEqual(young, {
    jobs: ['account_status'],
    told: [],
  })
  const nobody = await opened({
    stores: [
      { store: 'steam', signed_in: false },
    ],
    instances: [fresh],
    due: false,
  })
  assert.deepEqual(nobody.jobs, ['account_status'])
  for (const status of [
    {
      stores: [steam],
      instances: [good],
      due: true,
    },
    {
      stores: [steam],
      instances: [good, fresh],
      due: false,
    },
  ]) {
    const { jobs, told } = await opened(status)
    assert.deepEqual(jobs, ['account_status', 'account_renew'])
    assert.equal(told.length, 1)
  }
})
