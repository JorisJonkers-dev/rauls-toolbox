// SPDX-License-Identifier: GPL-3.0-only
/* The flows of the pages that came last: Versions, System, Collections, the first setup and the search. Each one does with the mouse
   and the keyboard what a player does, and looks whether a change is there afterwards. */
import type { Served } from './serve.ts'
import assert from 'node:assert/strict'
import { after, afterEach, before, beforeEach, it } from 'node:test'
import { Browser, ENTER } from './browser.ts'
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
afterEach(async () => {
  assert.deepEqual(browser.errors.splice(0), [])
  assert.deepEqual(browser.askedElsewhere(demo.url), [])
  assert.ok(await browser.run(() => document.documentElement.scrollWidth <= innerWidth), 'the page is wider than its window')
})

const DIALOG = '[role="dialog"]'
async function openPage(id: string): Promise<void> {
  await browser.click(`[data-act="nav"][data-arg="${id}"]`)
  await browser.until(`the page ${id} is open`, (page) => document.querySelector(`[data-arg="${page}"]`)?.getAttribute('aria-current') === 'page', id)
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
/* switches a mod of the open profile off or on */
async function turn(mod: string, word: string): Promise<void> {
  await openPage('mods')
  await browser.click(`[role="switch"][aria-label="${mod} enabled"]`)
  await yes(word)
}

it('a version is saved, says what changed since, and is opened again', async () => {
  await openPage('vers')
  await browser.shows('On no saved version', '.ui-row')
  await browser.click('button', 'Save a version')
  await browser.type('Dry weather')
  await browser.type(ENTER)
  await browser.shows('save the Profile Demo profile as the version Dry weather', DIALOG)
  await yes('Save')
  await browser.shows('The same as Dry weather', '.ui-row')

  await turn('Soft Weather', 'Disable')
  await openPage('vers')
  await browser.shows('Changed since Dry weather', '.ui-row')
  await browser.shows('Not the same: the mods and their order', '.ui-row')
  await browser.keep('versions')
  await browser.click('button', 'Drop the changes')
  await browser.shows('take the Profile Demo profile back to the version Dry weather: modlist.txt put back', DIALOG)
  await yes('Drop them')
  await browser.shows('The same as Dry weather', '.ui-row')
})

it('an older version names the mods that are gone, and the one that is open is not deleted', async () => {
  await openPage('vers')
  await pick('Before the weather options', 'Compare with now')
  await browser.shows('the Instance no longer has 1 Mod(s) of this version, so they are missing: Old Rain', DIALOG)
  await yes('Open it again')
  await browser.shows('The same as Before the weather', '.ui-row')
  await browser.click('[title="Before the weather options"], [aria-label="Before the weather options"]')
  assert.ok(await browser.run(() => [
    ...document.querySelectorAll('[role="menu"] button'),
  ].filter((one) => one.textContent.includes('Delete')).every((one) => one.matches(':disabled, [aria-disabled="true"]'))))
})

it('a stable point lists what came after it, and going back undoes that', async () => {
  await openPage('vers')
  await browser.shows('No stable point yet', '.ui-row')
  await browser.click('button', 'It runs well now')
  await yes('Record it')
  await browser.shows('As recorded stable')
  await turn('Paper Maps', 'Disable')
  await openPage('vers')
  await browser.shows('Changed since it was stable')
  await browser.click('.ui-row', 'Recorded as stable')
  await browser.shows('disable Paper Maps', '.ui-lines')
  await browser.click('button', 'Go back to it')
  await browser.shows('take back: disable Paper Maps', DIALOG)
  await yes('Go back')
  await browser.shows('As recorded stable')
})
