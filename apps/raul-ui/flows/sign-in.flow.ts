// SPDX-License-Identifier: GPL-3.0-only
/* Signing in to a store in the page of the window, over a made-up shell: the demo has no store, and the window of Raul has the real
   ones. No name, code or address here is anybody's. */
import type { Served } from './serve.ts'
import assert from 'node:assert/strict'
import { after, afterEach, before, beforeEach, it } from 'node:test'
import { Browser } from './browser.ts'
import { DIALOG } from './onDemo.ts'
import { serve } from './serve.ts'

const NAME = 'made-up-player'
const PASSWORD = 'made-up pass=word&1'
const ENTER = '\uE007'

/* The shell, as far as Settings asks it. It is put into the page as text, so it sees nothing of this file. */
function shell(): void {
  type Send = (event: unknown) => void
  const until = 1_802_592_000
  const signedIn = { steam: false, gog: false }
  const calls: unknown[] = []
  const opened: string[] = []
  let send: Send = () => {}
  let asked: string[] = []
  let count = 0
  const stores = (): unknown[] => (['steam', 'gog'] as const).map((store) => ({
    store,
    signed_in: signedIn[store],
    check: signedIn[store]
      ? {
          games: ['new-vegas'],
          checked_at: 1_800_000_000,
          valid_until: until,
        }
      : null,
  }))
  const status = (): unknown => ({
    stores: stores(),
    instances: [
      {
        instance: 'main',
        needs: ['new-vegas'],
        valid_until: signedIn.steam || signedIn.gog
          ? until
          : null,
        why: 'nobody has shown on this machine that they own the game',
      },
    ],
    due: false,
  })
  const answers: Record<string, () => unknown> = {
    account_status: status,
    config_list: () => ({
      file: 'config.toml',
      instances: [
        { name: 'main', folder: '/games/raul-main', current: true },
      ],
      settings: [],
    }),
    profile_list: () => ({
      selected: 'Default',
      profiles: [
        { name: 'Default', active: true },
      ],
    }),
  }
  const part = (step: string, more: object = {}): void => send({
    event: 'part',
    text: '',
    value: {
      step,
      says: `the store asks for ${step}`,
      address: null,
      rows: [],
      asks: true,
      hidden: false,
      ...more,
    },
  })
  const ended = (on: Send, result: object): void => on({ event: 'finished', result })
  const completed = (on: Send, value: unknown): void => ended(on, {
    status: 'completed',
    value,
    text: 'you are signed in',
    exit_code: 0,
  })
  function next(store: 'steam' | 'gog'): void {
    const step = asked.shift()
    if (step) {
      part(step, { hidden: step === 'password' })
      return
    }
    signedIn[store] = true
    completed(send, {
      store,
      games: ['new-vegas'],
      checked_at: 1_800_000_000,
      valid_until: until,
      instances: [],
    })
  }
  let store: 'steam' | 'gog' = 'steam'
  class Channel {
    onmessage: Send = () => {}
  }
  function invoke(command: string, args: { ask?: { job: string }; request?: { steam: boolean; password: boolean }; events?: Channel; text?: string }): unknown {
    const on: Send = (event) => args.events?.onmessage(event)
    const id = `run-${++count}`
    if (command === 'start') {
      const answer = answers[args.ask?.job ?? '']
      if (answer) {
        completed(on, answer())
      } else {
        ended(on, {
          status: 'failed',
          failure: { kind: 'refused', summary: 'the made-up shell does not know this' },
          exit_code: 2,
        })
      }
      return id
    }
    if (command === 'sign_in') {
      calls.push([command, args.request])
      send = on
      send({ event: 'started', job: 'account_login', changes: true })
      store = args.request?.steam
        ? 'steam'
        : 'gog'
      if (store === 'gog') {
        part('open', { address: 'https://example.test/sign-in' })
      } else if (args.request?.password) {
        asked = ['password', 'code', 'again']
        part('name')
      } else {
        const rows = Array.from({ length: 15 }, (_, y) => Array.from({ length: 29 }, (_, x) => '\u2588\u2580\u2584 '.charAt((x * 7 + y * 13 + x * y) % 4)).join(''))
        part('scan', { rows, asks: false, address: 'https://example.test/q' })
      }
      return id
    }
    if (command === 'answer') {
      calls.push([command, args.text])
      setTimeout(next, 100, store)
      return null
    }
    if (command === 'cancel') {
      calls.push([command])
      const cancelled = send
      setTimeout(ended, 100, cancelled, { status: 'cancelled', exit_code: 4 })
    }
    return command === 'describe'
      ? { schema_version: 1, jobs: [] }
      : null
  }
  Object.assign(globalThis, {
    __TAURI__: {
      core: {
        Channel,
        invoke: async (command: string, args: never) => invoke(command, args),
      },
    },
    madeUp: { calls, opened },
    open: (address: string) => {
      opened.push(address)
      return null
    },
  })
}
let page: Served
let browser: Browser
const madeUp = (what: 'calls' | 'opened'): Promise<unknown> => browser.run((of) => Reflect.get(Reflect.get(globalThis, 'madeUp'), of), what)
before(async () => {
  page = await serve('dist/desktop')
  browser = await Browser.open()
  await browser.before(shell)
})
after(async () => {
  await browser?.close()
  await page?.close()
})
beforeEach(async () => {
  await browser.go(page.url)
  await browser.click('[data-act="nav"][data-arg="settings"]')
  await browser.shows('Sign in to show that you own the game', '.ui-row')
})
afterEach(() => {
  assert.deepEqual(browser.errors.splice(0), [])
  assert.deepEqual(browser.askedElsewhere(page.url), [])
})

it('a password is hidden, and is nowhere in the page once it is sent', async () => {
  await browser.click('button', 'Sign in')
  await browser.shows('Waiting for your Steam app', DIALOG)
  await browser.until('there is a code', () => (document.querySelector('.ui-qr path')?.getAttribute('d')?.length ?? 0) > 1000)
  await browser.keep('sign-in-code')
  await browser.click(`${DIALOG} button`, 'Use a password')
  await browser.shows('the store asks for name', DIALOG)
  await browser.click('#storeAnswer')
  await browser.type(`${NAME}${ENTER}`)
  await browser.shows('the store asks for password', DIALOG)
  await browser.click('#storeAnswer')
  await browser.type(PASSWORD)
  const field = (): Promise<{ type: string; value: string }> => browser.run(() => {
    const { type, value } = document.querySelector<HTMLInputElement>('#storeAnswer')!
    return { type, value }
  })
  assert.deepEqual(await field(), { type: 'password', value: PASSWORD })
  await browser.keep('sign-in-password')
  await browser.type(ENTER)
  assert.deepEqual(await field(), { type: 'password', value: '' })
  await browser.shows('the store asks for code', DIALOG)
  assert.deepEqual(await field(), { type: 'text', value: '' })
  const holds = (text: string): Promise<boolean> => browser.run((typed) =>
    document.documentElement.outerHTML.includes(typed) || [
      ...document.querySelectorAll('input'),
    ].some((one) => one.value.includes(typed)), text)
  assert.equal(await holds(PASSWORD), false)
  await browser.click('#storeAnswer')
  await browser.type(`wrong${ENTER}`)
  await browser.shows('the store asks for again', `${DIALOG} [role="alert"]`)
  await browser.shows('the store asks for code', DIALOG)
  await browser.click('#storeAnswer')
  await browser.type(`M4D3U${ENTER}`)
  await browser.shows('You are signed in to Steam', DIALOG)
  assert.equal(await holds(NAME), false)
  await browser.click(`${DIALOG} button`, 'Close')
  await browser.shows('The account owns Fallout: New Vegas', '.ui-row')
  await browser.keep('sign-in-done')
  const request = { steam: true, gog: false, password: false }
  assert.deepEqual(await madeUp('calls'), [
    ['sign_in', request],
    ['cancel'],
    [
      'sign_in',
      { ...request, password: true },
    ],
    ['answer', NAME],
    ['answer', PASSWORD],
    ['answer', 'wrong'],
    ['answer', 'M4D3U'],
  ])
})

it('a dialog that is closed while it changes to a password begins no sign-in after it, and the next one asks its own store', async () => {
  await browser.click('button', 'Sign in')
  await browser.shows('Waiting for your Steam app', DIALOG)
  /* both presses at once: the sign-in with the code is still ending then */
  await browser.run((at) => {
    const press = (text: string): void => [
      ...document.querySelectorAll<HTMLElement>(`${at} button`),
    ].find((one) => one.innerText.trim() === text)?.click()
    press('Use a password')
    press('Cancel')
  }, DIALOG)
  await browser.until('the dialog is closed', (at) => !document.querySelector(at), DIALOG)
  await browser.click('.ui-row:nth-of-type(2) button', 'Sign in')
  await browser.shows('the store asks for open', DIALOG)
  await browser.click(`${DIALOG} button`, 'Cancel')
  await browser.until('the dialog is closed', (at) => !document.querySelector(at), DIALOG)
  const asked = await madeUp('calls')
  assert.deepEqual(Array.isArray(asked) && asked.filter(([call]) => call === 'sign_in'), [
    [
      'sign_in',
      { steam: true, gog: false, password: false },
    ],
    [
      'sign_in',
      { steam: false, gog: true, password: false },
    ],
  ])
})

it('GOG opens in the browser of the player, and closing the dialog ends the sign-in', async () => {
  await browser.click('.ui-row:nth-of-type(2) button', 'Sign in')
  await browser.shows('Sign in to GOG', DIALOG)
  await browser.click(`${DIALOG} button`, 'Open GOG')
  assert.deepEqual(await madeUp('opened'), ['https://example.test/sign-in'])
  await browser.click(`${DIALOG} button`, 'Cancel')
  await browser.until('the dialog is closed', (at) => !document.querySelector(at), DIALOG)
  assert.deepEqual(await madeUp('calls'), [
    [
      'sign_in',
      { steam: false, gog: true, password: false },
    ],
    ['cancel'],
  ])
})
