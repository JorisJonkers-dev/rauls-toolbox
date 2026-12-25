// SPDX-License-Identifier: GPL-3.0-only
/* The flows of what a player looks for when something is wrong or gone: the button that helps beside a refusal, the backups and the
   saves. Each one does with the mouse and the keyboard what a player does, and looks whether a change is there afterwards. */
import type { Browser } from './browser.ts'
import { it } from 'node:test'
import { DIALOG, onDemo } from './onDemo.ts'

let browser: Browser
const { openCommand, openPage, yes } = onDemo((opened) => void (browser = opened))

it('a refused Play has the button that helps beside the reason, and then the game starts', async () => {
  await openPage('system')
  await browser.click('.ui-row:nth-child(3) button', 'Play with it')
  await yes('Use it')
  await openPage('home')
  await browser.click('button', 'Play')
  await browser.shows('nvengine cannot start the game: it is not installed. Nothing was started', DIALOG)
  await browser.keep('play-refused')
  await browser.click('[data-test="do-first"]')
  await browser.shows('play the Instance Demo with original instead of nvengine', DIALOG)
  await browser.click(`${DIALOG} button`, 'Go on')
  await browser.shows('start the game with', DIALOG)
  await yes('Play')
  await browser.shows('Playing')
})

it('the Doctor has the page that helps with a finding, and the job that a command waits for', async () => {
  await openPage('doctor')
  await browser.click('[data-test="doctor-run"]')
  await browser.shows('Lantern Patch.esp', '.ui-row')
  await browser.keep('doctor')
  await browser.click('.ui-row button', 'Open Load order')
  await browser.shows('Load order', 'h1')

  /* a new Profile was never put together, so nothing can sort it */
  await openCommand('raul profile create')
  await browser.click('#job-name-0')
  await browser.type('Fresh')
  await browser.click('button', 'Start')
  await yes('Go on')
  await browser.click('button', 'Back')
  await openCommand('raul profile select')
  await browser.click('#job-name-0')
  await browser.type('Fresh')
  await browser.click('button', 'Start')
  await yes('Go on')
  await openPage('doctor')
  await browser.click('button', 'Run again')
  await browser.shows('has no Staging tree', '.ui-row')
  await browser.click('.ui-row button', 'Build the Staging tree')
  await yes('Go on')
  await browser.until('the sort is ready', () => [
    ...document.querySelectorAll('.ui-row'),
  ].some((row) => row.textContent.includes('Sort the load order') && row.textContent.includes('143 plugin(s)')))
})
