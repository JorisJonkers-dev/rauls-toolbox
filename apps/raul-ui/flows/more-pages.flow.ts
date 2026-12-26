// SPDX-License-Identifier: GPL-3.0-only
/* The flows of the pages that came last: Versions, System, Collections, the first setup and the search. Each one does with the mouse
   and the keyboard what a player does, and looks whether a change is there afterwards. */
import type { Browser } from './browser.ts'
import assert from 'node:assert/strict'
import { it } from 'node:test'
import { ENTER } from './browser.ts'
import { DIALOG, onDemo } from './onDemo.ts'

let browser: Browser
const { go, noDialog, openPage, pick, yes } = onDemo((opened) => void (browser = opened))

/* the keys as WebDriver writes them */
const DOWN = '\uE015'
const ESCAPE = '\uE00C'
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

it('the engine is changed, a newer one is found, got in the background, and taken back', async () => {
  await openPage('system')
  await browser.click('.ui-row button', 'Play with it')
  await browser.shows('play the Instance Demo with original instead of nv-rs', DIALOG)
  await yes('Use it')
  await browser.until('the game plays itself', () => [
    ...document.querySelectorAll('.ui-row'),
  ].some((row) => /own engine/.test(row.textContent) && row.textContent.includes('Plays it')))

  await browser.click('button', 'Look for one')
  await browser.shows('No version is offered', '.ui-notice')
  await browser.click('button', 'Take the newest ones')
  await browser.shows('change the engine channel from stable to rolling', DIALOG)
  await yes('Change')
  await browser.click('button', 'Get 1.3.0')
  await browser.shows('run nv-rs 1.3.0 in the place of 1.2.0, which is kept to go back to', DIALOG)
  await browser.keep('system-engine')
  await yes('Get it')
  await browser.shows('Getting a newer nv-rs')
  await openPage('home')
  await openPage('system')
  await browser.shows('Getting a newer nv-rs')
  await browser.until('it is there', () => !document.querySelector('.ui-jcard'))
  await browser.click('button', 'Go back to it')
  await yes('Go back')
  await browser.shows('Nv-rs 1.2.0 is the one that runs now', '.ui-toast')
})

it('a newer Raul shows what is new, and is downloaded, installed and taken back', async () => {
  await openPage('system')
  await browser.click('[role="tab"]', 'Updates')
  await browser.click('button', 'Look for a newer one')
  await browser.shows('A build uses all the processors')
  await browser.click('button', 'Get 0.5.0')
  await yes('Get it')
  await browser.shows('Getting the new release')
  await browser.click('button', 'Install 0.5.0')
  await yes('Install')
  await browser.shows('Version 0.5.0', '.ui-row')
  /* what the look said was about the version that ran then */
  assert.ok(!(await browser.text()).includes('You have the newest release'))
  assert.ok(!(await browser.text()).includes('A build uses all the processors'))
  await browser.click('button', 'Look for a newer one')
  await browser.shows('You have the newest release')
  await browser.click('button', 'Go back to 0.4.0')
  await yes('Go back')
  await browser.shows('Version 0.4.0', '.ui-row')
  assert.ok(!(await browser.text()).includes('You have the newest release'))
  await browser.click('button', 'Look for a newer one')
  await browser.shows('Get 0.5.0', 'button')
})

it('the files show the space and the trash, and take the last change back', async () => {
  await turn('Paper Maps', 'Disable')
  await openPage('system')
  await browser.click('[role="tab"]', 'Files')
  await browser.shows('142 GB free', '.ui-row')
  await browser.shows('1 change can be taken back', '.ui-row')
  await browser.keep('system-files')
  await browser.click('button', 'Undo the last change')
  await browser.shows('take back: disable Paper Maps', DIALOG)
  await yes('Undo')
  await browser.shows('There is no change to take back', '.ui-row')
  await browser.click('button', 'Open the trash')
  await browser.shows('Trash', `${DIALOG}`)
})

it('the logs are filtered by how bad it is, by a word and by the run', async () => {
  await openPage('system')
  await browser.click('[role="tab"]', 'Logs')
  await browser.shows('the game started', '.ui-log')
  await browser.click('.ui-seg button', 'Problems')
  await browser.until('only the problem is left', () => document.querySelectorAll('.ui-log-l').length === 1)
  await browser.click('.ui-seg button', 'All')
  await browser.click('.ui-fbar .ui-srch')
  await browser.type('LANTERN')
  await browser.until('only its lines are left', () => document.querySelectorAll('.ui-log-l').length === 2)
  await browser.keep('system-logs')
  await browser.type('?')
  await browser.shows('Nothing matches.', '.ui-log')
})

it('a bug report shows what goes in before it is written', async () => {
  await openPage('system')
  await browser.click('button', 'Report a bug')
  await browser.shows('write down what you did', DIALOG)
  await browser.keep('system-report')
  await browser.click(`${DIALOG} button`, 'See what goes in')
  await browser.shows('doctor.json', DIALOG)
  await browser.click(`${DIALOG} [role="switch"]`)
  await browser.shows('a word stands in for the name of every Mod and plugin', DIALOG)
  await browser.click(`${DIALOG} button`, 'Make it')
  await browser.shows('The file is made. Nothing was sent.', DIALOG)
})

it('a list is got and installed, the rest is done by hand, and a mod waits for its answers', async () => {
  await openPage('colls')
  await browser.shows('Cannot be read', '.ui-row')
  await browser.click('.ui-row', 'Demo Weather')
  await browser.shows('2 of 6 installed')
  await browser.click('button', 'Get and install')
  await browser.shows('Rainy Season stays out as long as nobody answers its installer', DIALOG)
  await yes('Get and install')
  /* the run goes on while another page is open */
  await openPage('vers')
  await openPage('colls')
  await browser.shows('2 mods installed into the profile Demo profile')
  await browser.shows('4 of 6 installed')
  await browser.shows('Old Signs', '.ui-group')
  await browser.keep('collections')

  await browser.click('button', 'Answer')
  await browser.shows('the installer asks Rain/How much, and nobody answered it')
  await browser.click('[role="radio"]', 'Heavy')
  await browser.click('button', 'Keep my answers')
  await yes('Keep them')
  await browser.shows('You answered', '.ui-row')
  await browser.keep('choices')

  await browser.click('[role="tab"]', 'Mods')
  await pick('More for this list', 'Look for my downloads')
  await yes('Look')
  await browser.shows('1 archive came')
  await pick('More for this list', 'Install what is here already')
  await browser.shows('install 2 Mod(s) into the Profile Demo profile', DIALOG)
  await yes('Install')
  await browser.shows('6 of 6 installed')
})

it('a run of a list is stopped and gone on with, and what came stays', async () => {
  await openPage('colls')
  await browser.click('.ui-row', 'Demo Weather')
  await browser.click('button', 'Get and install')
  await yes('Get and install')
  await browser.click('.ui-jcard button', 'Stop')
  await browser.shows('What came and what was installed stays', '.ui-notice')
  await browser.click('button', 'Go on')
  await yes('Go on')
  await browser.shows('2 mods installed into the profile Demo profile')
})

it('a list for both games says what comes first', async () => {
  await openPage('colls')
  await browser.click('.ui-row', 'Demo Two Games')
  await browser.shows('Tale of Two Wastelands is not in this instance yet', '.ui-notice')
  await browser.click('button', 'Get and install')
  await browser.shows('Refused, nothing was changed', DIALOG)
  await browser.click(`${DIALOG} button`, 'Close')
  await noDialog()
  await browser.click('.ui-notice button', 'Make it')
  await browser.shows('The two games', '.ui-group')
})

it('a collection of Nexus Mods becomes a list, and the profile is exported as one', async () => {
  await openPage('colls')
  await browser.click('button', 'From Nexus Mods')
  await browser.type('https://www.nexusmods.com/newvegas/collections/demo')
  await browser.type(ENTER)
  await browser.shows('save the collection Demo Collection, revision 4', DIALOG)
  await yes('Save it')
  await browser.shows('Demo Collection from Nexus Mods')
  await browser.click('[role="tab"]', 'Needs')
  await browser.shows('Lantern Core.esm', '.ui-row')

  await browser.click('[aria-label="Back"]')
  await browser.click('button', 'Export the profile')
  await browser.click(`${DIALOG} input#exportFile`)
  await browser.type('/home/you/my-mods.toml')
  await browser.click(`${DIALOG} button`, 'Continue')
  await browser.click(`${DIALOG} button`, 'Write it')
  await browser.shows('Nobody knows where these came from', DIALOG)
  await browser.shows('Paper Maps', DIALOG)
})

/* the demo as a computer on which Raul runs for the first time; the way over an empty page is what loads it again */
async function firstTime(): Promise<void> {
  await browser.go('about:blank')
  await go('#first')
  await browser.shows('get your game ready')
}
async function next(label = 'Next'): Promise<void> {
  await browser.click('[data-test="setup-next"]', label)
}
/* the step with the instance, whose folder is the one that Raul offers */
async function offered(folder: string): Promise<void> {
  await browser.until('a folder is offered', (path) => document.querySelector<HTMLInputElement>('#setupFolder')?.value === path, folder)
}

it('the first setup asks its questions, runs while another page is open, and ends with an instance', async () => {
  await firstTime()
  await next('Start')
  await browser.shows('/games/New Vegas', '[role="radio"][aria-checked="true"]')
  await browser.keep('setup-game')
  await next()
  await offered('/games/raul-main')
  await browser.shows('Next to the game', '.ui-fld-h')
  await browser.keep('setup-instance')
  await browser.click('#setupName')
  await browser.type('-2')
  await next()
  await browser.shows('No mods', '[role="radio"]')
  await browser.click('button', 'Back')
  await offered('/games/raul-main-2')
  await browser.click('#setupFolder')
  await browser.type('/more')
  await next()
  await browser.click('[role="radio"]', 'Mod Organizer 2')
  await next()
  await browser.shows('Required')
  await browser.click('input#setupMo2')
  await browser.type('/old/mo2')
  await next()
  await next()
  await browser.click('button', 'Skip')
  await browser.shows('The mods of /old/mo2', '.ui-kv')
  await next('Set it up')
  await browser.shows('add the Instance main-2 in /games/raul-main-2/more to the settings', DIALOG)
  await yes('Set it up')
  await next('Look around')
  await browser.shows('Setting up')
  await browser.click('button', 'Show')
  await browser.shows('main-2 is ready to play')
  await browser.keep('setup-done')
  await next('Done')
  await openPage('mods')
  await browser.shows('Old Lamps', '.ui-row')
})

it('the folder of Fallout 3 is named as that, and only its own engine is offered', async () => {
  await firstTime()
  await next('Start')
  await browser.shows('Fallout: New Vegas', '[role="radio"][aria-checked="true"]')
  await browser.click('#setupGame')
  await browser.type(`/games/Fallout 3${ENTER}`)
  await browser.shows('This is Fallout 3')
  await browser.click('[role="radio"]', 'Fallout: New Vegas')
  await browser.shows('Fallout: New Vegas', '[role="radio"][aria-checked="true"]')
  await browser.click('#setupGame')
  await browser.type(`/empty${ENTER}`)
  await browser.shows('There is no game in this folder')
  await next()
  await browser.shows('There is no game in this folder')
  await browser.click('[role="radio"]', 'Fallout: New Vegas')
  await browser.click('#setupGame')
  await browser.type('/games/Fallout 3')
  await next()
  await browser.until('an instance is offered', () => !!document.querySelector<HTMLInputElement>('#setupFolder')?.value)
  await next()
  await browser.shows('No mods', '[role="radio"]')
  await next()
  await browser.shows('nv-rs plays Fallout: New Vegas only')
  assert.deepEqual(await browser.run(() => [
    ...document.querySelectorAll<HTMLElement>('[role="radio"]'),
  ].length), 1)
  await browser.keep('setup-fallout3')
  await next()
  await browser.shows('Fallout 3, in /games/Fallout 3', '.ui-kv')
  assert.ok(!(await browser.text()).includes('Wastelands'))
})

it('a setup that is stopped goes on where it was, and starting over removes what it made', async () => {
  const stop = async (): Promise<void> => {
    await next('Start')
    await browser.shows('/games/New Vegas', '[role="radio"][aria-checked="true"]')
    await next()
    await offered('/games/raul-main')
    for (const words of [
      'No mods',
      'nv-rs',
      'Leave this out when',
    ]) {
      await next()
      await browser.shows(words, '.ui-setup-card')
    }
    await browser.click('button', 'Skip')
    await next('Set it up')
    await browser.shows('check the Instance', DIALOG)
    await yes('Set it up')
    await browser.click('.ui-jcard button', 'Stop')
    await browser.shows('These steps are left')
  }
  await firstTime()
  await stop()
  await browser.click('button', 'Go on')
  await browser.shows('make the empty Profile Default', DIALOG)
  await yes('Go on')
  await browser.shows('main is ready to play')

  await firstTime()
  await stop()
  await next('Back to the questions')
  for (let i = 0; i < 6; i++) await browser.click('button', 'Back')
  await browser.shows('The setup stopped halfway')
  await browser.click('button', 'Start over')
  await browser.shows('remove the Instance main', DIALOG)
  await yes('Remove it')
  await browser.shows('get your game ready')
  await browser.click('button', 'Not now')
  await openPage('mods')
  await browser.shows('No profile is open')
})

it('the search opens a page, a mod, a plugin and a command with the keyboard, and is closed with Escape', async () => {
  const search = async (text: string, found: string): Promise<void> => {
    await browser.run(() => {
      document.dispatchEvent(new KeyboardEvent('keydown', { key: 'k', ctrlKey: true, bubbles: true }))
    })
    await browser.shows('Home', `${DIALOG} [aria-selected="true"]`)
    await browser.type(text)
    await browser.shows(found, `${DIALOG} [aria-selected="true"]`)
  }
  await search('vers', 'Versions')
  await browser.type(ENTER)
  await browser.shows('Before the weather', '.ui-row')

  await browser.click('button', 'Search pages, mods and commands')
  await browser.type('soft')
  await browser.shows('Soft Weather', `${DIALOG} [aria-selected="true"]`)
  await browser.keep('search')
  await browser.type(ENTER)
  await noDialog()
  await browser.shows('Soft Weather', '.ui-row')
  await browser.until('only what was searched for is shown', () => !document.body.innerText.includes('Paper Maps'))

  await search('paper maps.e', 'Paper Maps.esp')
  await browser.type(ENTER)
  await browser.shows('Paper Maps.esp', '.ui-row')
  await browser.until('only what was searched for is shown', () => !document.body.innerText.includes('Demo Base.esm'))

  await search('trash', 'raul')
  await browser.type(DOWN)
  await browser.type(ESCAPE)
  await noDialog()
  /* the dialog of the change has the focus, and not the button that opened the search */
  await browser.click('button', 'Search pages, mods and commands')
  await browser.type('testing')
  await browser.shows('Testing', `${DIALOG} [aria-selected="true"]`)
  await browser.type(ENTER)
  await browser.shows('Open the profile', DIALOG)
  await browser.until('the dialog has the focus', (at) => !!document.activeElement?.closest(at), DIALOG)
  await browser.type(ESCAPE)
  await noDialog()
  await browser.until('the focus is back', () => document.activeElement?.getAttribute('aria-label') === 'Search (Ctrl K)')
  await search('raul doctor', 'raul doctor')
  await browser.type(ENTER)
  await browser.shows('Start')
})

it('the list of the keys is opened and closed with the keyboard', async () => {
  await browser.run(() => {
    document.dispatchEvent(new KeyboardEvent('keydown', { key: 'k', ctrlKey: true, bubbles: true }))
  })
  await browser.type('shortcuts')
  await browser.shows('Show the keys', `${DIALOG} [aria-selected="true"]`)
  await browser.type(ENTER)
  await browser.shows('Back and forward through the pages', DIALOG)
  await browser.type(ESCAPE)
  await noDialog()
})

it('a page that is a design only says so, and the arrows go back and forward through the pages', async () => {
  await openPage('stab')
  await browser.shows('This page is a design')
  await browser.keep('design')
  await openPage('vers')
  await browser.shows('Before the weather', '.ui-row')
  await browser.until('nothing about a design', () => !document.body.innerText.includes('This page is a design'))
  await browser.click('[title="Back (Alt+Left)"]')
  await browser.shows('Stability', '[aria-current="page"]')
  await browser.run(() => {
    document.dispatchEvent(new KeyboardEvent('keydown', { key: 'ArrowRight', altKey: true, bubbles: true }))
  })
  await browser.shows('Versions', '[aria-current="page"]')
})
