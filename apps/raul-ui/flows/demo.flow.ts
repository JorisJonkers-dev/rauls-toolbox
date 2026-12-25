// SPDX-License-Identifier: GPL-3.0-only
/* The flows of the demo: what its feature page (docs/features/front-end-demo.md) promises, done with the mouse and the keyboard
   in a browser. They are the acceptance tests of the front end. */
import type { Served } from './serve.ts'
import assert from 'node:assert/strict'
import { after, afterEach, before, beforeEach, it } from 'node:test'
import { Browser, ENTER, TAB } from './browser.ts'
import { serve } from './serve.ts'

let demo: Served
let browser: Browser
before(async () => {
  demo = await serve('dist')
  browser = await Browser.open()
})
after(async () => {
  await browser?.close()
  await demo?.close()
})

beforeEach(async () => {
  await browser.go(demo.url)
  await browser.shows('Demo data: nothing here is checked or changed on your computer')
})

/* whatever a flow does, the page works without a fault and asks nobody else for anything */
afterEach(() => {
  assert.deepEqual(browser.errors.splice(0), [])
  assert.deepEqual(browser.askedElsewhere(demo.url), [])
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

it('every page of the sidebar opens and has something of its own on it', async () => {
  const ids = await browser.run(() => [
    ...document.querySelectorAll<HTMLElement>('nav [data-act="nav"]'),
  ].map((item) => item.dataset.arg ?? ''))
  assert.ok(ids.length > 10, ids.join())
  const seen = new Set<string>()
  for (const id of ids) {
    await openPage(id)
    seen.add(await browser.text('.main'))
    await browser.keep(`demo-${id}`)
  }
  assert.equal(seen.size, ids.length, 'two pages show the same')
  assert.ok(!seen.has(''))
})

it('the Doctor shows its findings, problems first, and keeps them while another page is open', async () => {
  await openPage('doctor')
  await browser.click('button', 'Run all checks')
  await browser.shows('Checking your setup')
  await browser.click('button', 'Run again')
  await browser.shows('Checking your setup')
  await browser.shows('Run again', 'button')
  const kinds = await browser.run(() => [
    ...document.querySelectorAll<HTMLElement>('.ui-row .ui-stt'),
  ].map((one) => one.innerText.trim()))
  assert.ok(kinds.includes('Problem') && kinds.includes('Warning'), kinds.join())
  assert.ok(kinds.lastIndexOf('Problem') < kinds.indexOf('Warning'), kinds.join())
  const result = await browser.text('.main')
  await openPage('home')
  await openPage('doctor')
  assert.equal(await browser.text('.main'), result)
})

it('a run of the Doctor stops when somebody cancels it', async () => {
  await openPage('doctor')
  await browser.click('button', 'Run all checks')
  await browser.click('button', 'Cancel')
  await browser.shows('Cancelled', '.ui-notice')
  await browser.shows('Run again', 'button')
})

it('the lines of `raul logs` come in one by one until somebody cancels', async () => {
  await openCommand('raul logs')
  await browser.click('.ui-setrow button', 'Follow')
  await browser.click('button', 'Start')
  const lines = (): number => document.querySelector<HTMLElement>('.ui-logbox')?.innerText.trim().split('\n').length ?? 0
  await browser.until('a line is there', lines)
  const first = await browser.run(lines)
  await browser.until('more lines came', (before) =>
    (document.querySelector<HTMLElement>('.ui-logbox')?.innerText.trim().split('\n').length ?? 0) > before, first)
  await browser.click('button', 'Cancel')
  await browser.shows('Cancelled', '.ui-notice')
})

it('a missing value is named at its field, and nothing starts', async () => {
  await openCommand('raul my-helper clean')
  await browser.click('button', 'Start')
  await browser.shows('Required', '.ui-setrow')
  assert.doesNotMatch(await browser.text('.main'), /Start anyway/)
})

it('a command that changes something asks first, and the keyboard can answer', async () => {
  await openCommand('raul my-helper clean')
  await browser.click('#job-plugin-0')
  await browser.type('Better Roads.esp')
  await browser.click('button', 'Start')
  await browser.shows('This changes something on your computer.', '.ui-notice')
  assert.doesNotMatch(await browser.text('.main'), /records cleaned/)
  await browser.type(`${TAB}${TAB}${ENTER}`)
  await browser.shows('Better Roads.esp: 12 records cleaned')
})

it('a command that fails says why', async () => {
  await openCommand('raul my-helper clean')
  await browser.click('#job-plugin-0')
  await browser.type('broken.esp')
  await browser.click('button', 'Start')
  await browser.click('button', 'Start anyway')
  await browser.shows('the tool stopped with exit code 1')
})

it('the gallery draws every shared component', async () => {
  await browser.go(`${demo.url}gallery/gallery.html`)
  await browser.shows('Buttons')
})
