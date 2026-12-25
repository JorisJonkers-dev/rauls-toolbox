// SPDX-License-Identifier: GPL-3.0-only
/* The flows of the pages that run on the jobs of Raul: each one does with the mouse and the keyboard what a player does, and looks
   whether a change on one page is there on the next. */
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
async function openCommand(name: string): Promise<void> {
  await openPage('commands')
  await browser.click('.ui-row', name)
  await browser.shows(name, 'h1')
}
async function noDialog(): Promise<void> {
  await browser.until('the dialog is closed', (at) => !document.querySelector(at), DIALOG)
}

it('a command shows what it would change, and changes nothing until the yes', async () => {
  await openCommand('raul profile rename')
  await browser.click('#job-name-0')
  await browser.type('Testing')
  await browser.click('#job-to-0')
  await browser.type('Trials')
  await browser.click('button', 'Start')
  await browser.shows('rename the Profile Testing to Trials', DIALOG)
  await browser.keep('plan')
  await browser.click(`${DIALOG} button`, 'Cancel')
  await noDialog()
  await browser.click('button', 'Back')
  await openCommand('raul profile list')
  await browser.click('button', 'Start')
  await browser.shows('* Demo profile Testing', '.ui-logbox')
})

it('the keyboard goes on with a plan, and Tab stays in the dialog', async () => {
  await openCommand('raul profile rename')
  await browser.click('#job-name-0')
  await browser.type('Testing')
  await browser.click('#job-to-0')
  await browser.type('Trials')
  await browser.click('button', 'Start')
  await browser.shows('rename the Profile Testing to Trials', DIALOG)
  /* the list, Cancel, Go on, and the list again */
  await browser.type(`${TAB}${TAB}${TAB}${TAB}`)
  assert.ok(await browser.run((at) => !!document.querySelector(at)?.contains(document.activeElement), DIALOG))
  await browser.type(`${TAB}${TAB}${ENTER}`)
  await browser.shows('Done: rename the Profile Testing to Trials', '.ui-toast')
  await browser.click('.ui-toast button', 'Undo')
  await browser.shows('take back: rename the Profile Testing to Trials', DIALOG)
  await browser.click(`${DIALOG} button`, 'Undo')
  await noDialog()
})

it('a job that refuses says why, and what is shown can be tried again', async () => {
  await openCommand('raul profile delete')
  await browser.click('#job-name-0')
  await browser.type('Demo profile')
  await browser.click('button', 'Start')
  await browser.shows('Refused, nothing was changed', DIALOG)
  await browser.shows('Demo profile is the selected profile and cannot be deleted; select another profile first', DIALOG)
  await browser.shows('Try again', `${DIALOG} button`)
  await browser.click(`${DIALOG} button`, 'Close')
  await noDialog()
})

it('another profile is opened from the top bar, and a new one is made with the keyboard', async () => {
  const chip = '[data-tour="profile-menu"]'
  await browser.shows('Demo profile', chip)
  await browser.click(chip)
  await browser.click('[role="menu"] button', 'Testing')
  await browser.shows('make Testing the active Profile of the Instance Demo', DIALOG)
  await browser.click(`${DIALOG} button`, 'Open')
  await browser.shows('Testing', chip)
  await noDialog()
  await browser.click(chip)
  await browser.click('[role="menu"] button', 'New profile')
  await browser.type('Winter')
  await browser.type(ENTER)
  await browser.shows('make the empty Profile Winter', DIALOG)
  await browser.type(`${TAB}${TAB}${TAB}${ENTER}`)
  await browser.shows('Done: make the empty Profile Winter', '.ui-toast')
  await browser.click(chip)
  await browser.shows('Winter', '[role="menu"]')
})

it('a profile is copied with its saves, renamed and deleted, and the open one is not', async () => {
  const chip = '[data-tour="profile-menu"]'
  const from = (name: string): string => `[aria-label="${name} options"], [title="${name} options"]`
  await browser.click(chip)
  await browser.click('[role="menu"] button', 'Manage profiles')
  await browser.shows('Profiles of Demo', DIALOG)
  await browser.click(from('Testing'))
  await browser.click('[role="menu"] button', 'Copy')
  await browser.type('Trials')
  await browser.type(ENTER)
  await browser.shows('copy the Profile Testing to Trials', DIALOG)
  await browser.click(`${DIALOG} [role="switch"]`)
  await browser.shows('copy its saves too', DIALOG)
  await browser.click(`${DIALOG} button`, 'Copy')
  await browser.shows('Trials', `${DIALOG} .ui-row`)
  await browser.click(from('Trials'))
  await browser.click('[role="menu"] button', 'Delete')
  await browser.click(`${DIALOG} button`, 'Delete')
  await browser.until('the copy is gone', () => ![
    ...document.querySelectorAll('.ui-row'),
  ].some((row) => row.textContent.includes('Trials')))
  await browser.click(from('Demo profile'))
  assert.ok(await browser.run(() => [
    ...document.querySelectorAll('[role="menu"] button'),
  ]
    .filter((one) => /Rename|Delete/.test(one.textContent))
    .every((one) => one.matches(':disabled, [aria-disabled="true"]'))))
})
