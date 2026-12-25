// SPDX-License-Identifier: GPL-3.0-only
/* What the flows of the demo share: a new demo in one browser for each flow, what holds after every one, and the steps that most of
   them take. A flow file calls onDemo() once, and is handed the browser when that is open. */
import type { Served } from './serve.ts'
import assert from 'node:assert/strict'
import { after, afterEach, before, beforeEach } from 'node:test'
import { Browser } from './browser.ts'
import { serve } from './serve.ts'

export const DIALOG = '[role="dialog"]'

export interface Demo {
  /** Opens another address of the demo. */
  go: (hash: string) => Promise<void>
  openPage: (id: string) => Promise<void>
  openCommand: (name: string) => Promise<void>
  noDialog: () => Promise<void>
  /** Presses a button of the dialog, which closes. */
  yes: (label: string) => Promise<void>
  /** Opens a menu and chooses from it. */
  pick: (menu: string, item: string) => Promise<void>
}

export function onDemo(ready: (browser: Browser) => void): Demo {
  let demo: Served
  let browser: Browser
  before(async () => {
    demo = await serve('dist')
    browser = await Browser.open()
    ready(browser)
  })
  after(async () => {
    await browser?.close()
    await demo?.close()
  })
  beforeEach(async () => {
    await browser.go(demo.url)
    await browser.shows('Demo data: nothing here is checked or changed on your computer')
  })
  afterEach(async () => {
    assert.deepEqual(browser.errors.splice(0), [])
    assert.deepEqual(browser.askedElsewhere(demo.url), [])
    assert.ok(await browser.run(() => document.documentElement.scrollWidth <= innerWidth), 'the page is wider than its window')
  })

  async function openPage(id: string): Promise<void> {
    await browser.click(`[data-act="nav"][data-arg="${id}"]`)
    await browser.until(`the page ${id} is open`, (page) => document.querySelector(`[data-arg="${page}"]`)?.getAttribute('aria-current') === 'page', id)
  }
  async function openCommand(name: string): Promise<void> {
    await openPage('commands')
    await browser.click('.ui-row', name)
    await browser.shows(name, 'h1')
  }
  async function noDialog(): Promise<void> {
    await browser.until('the dialog is closed', (at) => !document.querySelector(at), DIALOG)
  }
  async function yes(label: string): Promise<void> {
    await browser.click(`${DIALOG} button`, label)
    await noDialog()
  }
  async function pick(menu: string, item: string): Promise<void> {
    await browser.click(`[aria-label="${menu}"], [title="${menu}"]`)
    await browser.click('[role="menu"] button', item)
  }
  return {
    go: (hash) => browser.go(`${demo.url}${hash}`),
    openPage,
    openCommand,
    noDialog,
    yes,
    pick,
  }
}
