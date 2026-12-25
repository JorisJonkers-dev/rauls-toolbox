// SPDX-License-Identifier: GPL-3.0-only
/* The flows of what a player looks for when something is wrong or gone: the button that helps beside a refusal, the backups and the
   saves. Each one does with the mouse and the keyboard what a player does, and looks whether a change is there afterwards. */
import type { Browser } from './browser.ts'
import assert from 'node:assert/strict'
import { it } from 'node:test'
import { DIALOG, onDemo } from './onDemo.ts'

let browser: Browser
const { openCommand, openPage, pick, yes } = onDemo((opened) => void (browser = opened))

async function turn(mod: string, word: string): Promise<void> {
  await openPage('mods')
  await browser.click(`[role="switch"][aria-label="${mod} enabled"]`)
  await yes(word)
}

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

it('a backup is made, kept, and put back, and the state before is a new one', async () => {
  await openPage('backups')
  await browser.shows('Made by Mod Organizer 2', '.ui-row')
  await browser.shows('Version Before the weather', '.ui-row')
  await browser.click('button', 'Make a backup')
  await browser.shows('make a snapshot of the lists of the Profile Demo profile', DIALOG)
  await browser.click(`${DIALOG} [role="switch"]`)
  await browser.shows('with its saves', DIALOG)
  await yes('Make it')
  await browser.shows('With saves', '.ui-row')

  /* the newest one is the first row: something changes after it, and it brings that back */
  await turn('Soft Weather', 'Disable')
  await openPage('backups')
  await browser.keep('backups')
  await browser.click('.ui-row button', 'Put back')
  await browser.shows('the state of now is kept as a new snapshot first', DIALOG)
  await yes('Put them back')
  await openPage('mods')
  await browser.until('the mod is on again', () => document.querySelector('[aria-label="Soft Weather enabled"]')?.getAttribute('aria-checked') === 'true')
})

it('a backup that is kept stays when old ones go, and the question says that there is no undo', async () => {
  await openPage('backups')
  await browser.click('button', 'Remove old ones')
  await browser.shows('Nothing to change', DIALOG)
  await browser.click(`${DIALOG} button`, 'Close')
  await browser.click('button', 'Make a backup')
  await yes('Make it')
  await browser.click('.ui-row [aria-label^="Options of the backup"], .ui-row [title^="Options of the backup"]')
  await browser.click('[role="menu"] button', 'Keep it')
  await browser.shows('so that it is kept when old ones are removed', DIALOG)
  await yes('Keep it')
  await browser.shows('Kept', '.ui-row')
  await browser.click('button', 'Make a backup')
  await yes('Make it')
  await browser.click('button', 'Make a backup')
  await yes('Make it')
  await browser.click('button', 'Remove old ones')
  await browser.shows('remove 1 snapshot(s) of the Profile Demo profile for good', DIALOG)
  await browser.shows('There is no undo for this', DIALOG)
  await yes('Remove them')
  await browser.shows('Kept', '.ui-row')
})

it('the saves say what they need, are copied and put back, and one that is deleted says there is no undo', async () => {
  await openPage('backups')
  await browser.click('[role="tab"]', 'Saves')
  await browser.shows('1 plugin not active', '.ui-row')
  await browser.click('.ui-row', 'Save 1.fos')
  await browser.shows('Old Rain.esp', '.ui-lines')
  await browser.shows('No backup of the saves yet')
  await browser.click('button', 'Back up the saves')
  await browser.shows('copy the 3 save(s) of the Profile Demo profile', DIALOG)
  await yes('Copy them')
  await browser.shows('3 saves', '.ui-row')
  await pick('Save 2.fos options', 'Delete')
  await browser.shows('move Save 2.fos of the Profile Demo profile to the trash of the Instance', DIALOG)
  await browser.shows('Undo does not bring a save back', DIALOG)
  await browser.keep('saves')
  await yes('Delete')
  await browser.until('the save is gone', () => !document.querySelector('.main')?.textContent.includes('Save 2.fos'))
  await browser.click('.ui-row button', 'Put back')
  await browser.shows('the 2 save(s) there now are copied to a new backup first', DIALOG)
  await yes('Put them back')
  await browser.shows('Save 2.fos', '.ui-row')
  /* the state before is a backup too, so there are two of them below the three saves */
  await browser.shows('2 saves', '.ui-row')
  assert.equal(await browser.run(() => document.querySelectorAll('.ui-group .ui-row').length), 5)
})

it('the answers that a player gave to an installer are seen, changed, and taken back', async () => {
  await openPage('mods')
  await browser.click('button', 'Install mod')
  await browser.click(`${DIALOG} [role="radio"]`, 'Rainy Season')
  await browser.click(`${DIALOG} button`, 'Next')
  await browser.shows('A shower now and then.', DIALOG)
  await browser.click(`${DIALOG} [role="radio"]`, 'Heavy')
  await browser.click(`${DIALOG} button`, 'Next')
  await browser.shows('Water stays on the ground.', DIALOG)
  await browser.click(`${DIALOG} button`, 'Next')
  await browser.click(`${DIALOG} button`, 'Install')
  await yes('Install')

  const marked = (name: string): boolean => [
    ...document.querySelectorAll('[role="dialog"] [role="radio"]'),
  ].some((one) => one.textContent.includes(name) && one.getAttribute('aria-checked') === 'true')
  await pick('Rainy Season options', 'Answers of its installer')
  await browser.until('what was answered is marked', marked, 'Heavy')
  await browser.keep('answers')
  await browser.click(`${DIALOG} [role="radio"]`, 'Light')
  await browser.click(`${DIALOG} button`, 'Next')
  await browser.shows('Water stays on the ground.', DIALOG)
  await browser.click(`${DIALOG} button`, 'Next')
  await browser.click(`${DIALOG} button`, 'Install')
  await browser.shows('install again the Mod Rainy Season with other answers', DIALOG)
  await yes('Install')
  await browser.click('.ui-toast button', 'Undo')
  await yes('Undo')
  await pick('Rainy Season options', 'Answers of its installer')
  await browser.until('the old answer is back', marked, 'Heavy')
})

it('a saved list is deleted and put back, and one that Raul carries has no such thing', async () => {
  await openPage('colls')
  await browser.shows('Comes with Raul', '.ui-row')
  assert.equal(await browser.run(() => document.querySelector('[title="Demo Weather options"], [aria-label="Demo Weather options"]')), null)
  await pick('half-written options', 'Delete')
  await browser.shows('delete the saved list half-written', DIALOG)
  await browser.shows('you can put it back from there', DIALOG)
  await yes('Delete')
  await browser.shows('Deleted lists')
  await browser.keep('deleted-lists')
  await browser.click('.ui-row button', 'Put back')
  await browser.shows('put the deleted list half-written back', DIALOG)
  await yes('Put it back')
  await browser.until('nothing is deleted any longer', () => !document.querySelector('.main')?.textContent.includes('Deleted lists'))
  await browser.shows('Cannot be read', '.ui-row')
})

it('the add-ons and the tools say where they stand, and are updated and fetched after the yes', async () => {
  await openPage('tools')
  await browser.shows('Something is new', '.ui-row')
  await browser.click('button', 'Update the add-ons')
  await browser.shows('bring Demo Porch Lamps up to date with Better Doors.esp', DIALOG)
  await yes('Go on')
  await browser.shows('Up to date', '.ui-row')
  await browser.keep('tools')
  await browser.click('.ui-row button', 'Fetch')
  await browser.shows('fetch demo-masterlist 2026.11 from', DIALOG)
  await yes('Fetch it')
  await browser.shows('Here and checked', '.ui-row')

  /* the add-on is a mod, and one that is removed stays away until Undo */
  await pick('Demo Porch Lamps options', 'Remove')
  await browser.shows('Raul does not make it again by itself', DIALOG)
  await yes('Remove')
  await browser.shows('Switched off', '.ui-row')
  await browser.click('.ui-toast button', 'Undo')
  await yes('Undo')
  await browser.shows('Up to date', '.ui-row')

  await browser.click('.ui-row button', 'Check it')
  await browser.shows('raul tools trust', 'h1')
})

it('a folder is chosen in the dialog of the system, and typing one still works', async () => {
  /* the demo has a player who always chooses the same folder */
  await openPage('settings')
  await browser.click('[title="Choose the folder"]')
  await browser.shows('/home/demo/chosen', DIALOG)
  await yes('Change')
  const holds = (at: string, path: string): boolean => document.querySelector<HTMLInputElement>(at)?.value === path
  await browser.until('the setting has the folder', holds, '#loc-game\\.newvegas', '/home/demo/chosen')

  await openPage('colls')
  await browser.click('.ui-row', 'Demo Weather')
  await pick('More for this list', 'Look in another folder')
  await browser.click('#nameIn')
  await browser.type('/home/demo/typed')
  await browser.click(`${DIALOG} [title="Choose the folder"]`)
  await browser.until('the choice takes the place of what was typed', holds, '#nameIn', '/home/demo/chosen')
  await browser.keep('folder')
  await browser.click(`${DIALOG} button`, 'Look')
  await browser.shows('/home/demo/chosen', DIALOG)
  await browser.click(`${DIALOG} button`, 'Cancel')
})
