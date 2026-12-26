// SPDX-License-Identifier: GPL-3.0-only
/* The flows of the pages that run on the jobs of Raul: each one does with the mouse and the keyboard what a player does, and looks
   whether a change on one page is there on the next. */
import type { Browser } from './browser.ts'
import assert from 'node:assert/strict'
import { it } from 'node:test'
import { ENTER, TAB } from './browser.ts'
import { DIALOG, onDemo } from './onDemo.ts'

let browser: Browser
const { noDialog, openCommand, openPage } = onDemo((opened) => void (browser = opened))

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
  const chip = '[data-test="profile-menu"]'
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
  const chip = '[data-test="profile-menu"]'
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

/* Alt+Up on the name of a row: the browser helper presses one key at a time */
async function altUp(row: string): Promise<void> {
  await browser.run((k) => document.querySelector(`[data-k="${CSS.escape(k)}"]`)?.dispatchEvent(new KeyboardEvent('keydown', { key: 'ArrowUp', altKey: true, bubbles: true })), row)
}
/* takes a handle and lets it go on the upper edge of something */
async function drag(grip: string, onto: string): Promise<void> {
  await browser.run((from, to) => {
    const at = (selector: string): { el: Element | null; clientX: number; clientY: number } => {
      const el = document.querySelector(selector)
      const box = el?.getBoundingClientRect()
      return { el, clientX: (box?.x ?? 0) + 8, clientY: (box?.y ?? 0) + 2 }
    }
    const start = at(from)
    const end = at(to)
    start.el?.dispatchEvent(new PointerEvent('pointerdown', { ...start, bubbles: true }))
    document.dispatchEvent(new PointerEvent('pointermove', end))
    document.dispatchEvent(new PointerEvent('pointerup', end))
  }, grip, onto)
}
/* the names of the rows of a list, from top to bottom */
function names(): Promise<string[]> {
  return browser.run(() => [
    ...document.querySelectorAll('.ui-row .ui-nm'),
  ].map((one) => one.textContent.trim()))
}

it('a mod is switched off, the profile knows it, and undo brings it back', async () => {
  await openPage('mods')
  await browser.shows('Better Doors', '.ui-row')
  await browser.click('[role="switch"][aria-label="Paper Maps enabled"]')
  await browser.shows('disable Paper Maps in the Profile Demo profile', DIALOG)
  await browser.click(`${DIALOG} button`, 'Disable')
  await browser.shows('Done: disable Paper Maps', '.ui-toast')
  await browser.shows('Paper Maps', '.ui-row')
  await browser.until('its switch is off', () => !!document.querySelector('[role="switch"][aria-label="Paper Maps disabled"]'))
  await browser.click('.ui-toast button', 'Undo')
  await browser.shows('take back: disable Paper Maps in the Profile Demo profile', DIALOG)
  await browser.click(`${DIALOG} button`, 'Undo')
  await browser.until('its switch is on again', () => !!document.querySelector('[role="switch"][aria-label="Paper Maps enabled"]'))
})

it('a mod moves with Alt and an arrow, and its detail says what it shares', async () => {
  await openPage('mods')
  await browser.shows('Better Doors', '.ui-row')
  await browser.click('.ui-row', 'Better Doors')
  await browser.shows('1 file also in Soft Weather. Better Doors wins.', '.ui-row')
  assert.deepEqual((await names()).slice(0, 2), ['Better Doors', 'Soft Weather'])
  await altUp('mod:Soft Weather')
  await browser.shows('change the place of Soft Weather', DIALOG)
  await browser.type(`${TAB}${TAB}${TAB}${ENTER}`)
  await browser.until('it is at the top', () => document.querySelector('.ui-row .ui-nm')?.textContent.trim() === 'Soft Weather')
  await browser.shows('1 file also in Soft Weather. Soft Weather wins.', '.ui-row')
})

it('the detail of a mod says which archive wins, and what the original game lacks for it', async () => {
  const wins = '2 files also in Better Doors (Better Doors.bsa). Paper Maps wins through its .override file.'
  await openPage('mods')
  await browser.click('.ui-row', 'Paper Maps')
  await browser.shows(wins, '.ui-row')
  await browser.click('.ui-row', 'Better Doors')
  await browser.shows('1 file also in Soft Weather (loose files). Soft Weather wins.', '.ui-row')
  assert.equal(await browser.run(() => document.body.innerText.includes('Needs a plugin')), false)
  await openPage('system')
  await browser.click('.ui-row:nth-child(2) button', 'Play with it')
  await browser.click(`${DIALOG} button`, 'Use it')
  await noDialog()
  await openPage('mods')
  await browser.shows('Needs a plugin', '.ui-row')
  await browser.click('.ui-row', 'Paper Maps')
  await browser.shows(wins, '.ui-row')
  await browser.shows('The original game reads .override files only with the script extender plugin JIP LN', '.ui-row')
  await browser.keep('mods-archives')
})

it('a mod is dragged into another group', async () => {
  await openPage('mods')
  await browser.shows('Better Doors', '.ui-row')
  await drag('[data-grip="mod"][data-id="Lantern Patch"]', '[data-drop="Paper Maps"]')
  await browser.shows('change the place of Lantern Patch', DIALOG)
  await browser.click(`${DIALOG} button`, 'Move')
  await noDialog()
  await browser.until('it is above Paper Maps', () => {
    const all = [
      ...document.querySelectorAll('.ui-row .ui-nm'),
    ].map((one) => one.textContent.trim())
    return all.indexOf('Lantern Patch') === all.indexOf('Paper Maps') - 1
  })
})

it('a download is installed after the questions of its installer', async () => {
  await openPage('mods')
  await browser.click('button', 'Install mod')
  await browser.click(`${DIALOG} [role="radio"]`, 'Rainy Season')
  await browser.click(`${DIALOG} button`, 'Next')
  await browser.shows('A shower now and then.', DIALOG)
  await browser.click(`${DIALOG} [role="radio"]`, 'Heavy')
  await browser.click(`${DIALOG} button`, 'Next')
  await browser.shows('Water stays on the ground.', DIALOG)
  await browser.click(`${DIALOG} [role="checkbox"]`, 'Puddles')
  await browser.click(`${DIALOG} button`, 'Next')
  await browser.shows('Rain/How much', DIALOG)
  await browser.shows('Heavy', DIALOG)
  await browser.click(`${DIALOG} button`, 'Install')
  await browser.shows('install the Mod Rainy Season', DIALOG)
  await browser.click(`${DIALOG} button`, 'Install')
  await browser.shows('Rainy Season', '.ui-row')
  await noDialog()
})

it('a mod that others need is removed only when the player says so, and the trash holds it', async () => {
  await openPage('mods')
  await browser.click('button', 'Install mod')
  await browser.click(`${DIALOG} [role="radio"]`, 'Lantern Core')
  await browser.click(`${DIALOG} button`, 'Next')
  await browser.click(`${DIALOG} button`, 'Install')
  await browser.shows('install the Mod Lantern Core', DIALOG)
  await browser.click(`${DIALOG} button`, 'Install')
  await browser.shows('Lantern Core', '.ui-row')
  await noDialog()
  await browser.click('[title="Lantern Core options"]')
  await browser.click('[role="menu"] button', 'Remove')
  await browser.shows('Lantern Patch need a plugin of Lantern Core', DIALOG)
  await browser.click(`${DIALOG} [role="switch"]`)
  await browser.shows('move the Mod Lantern Core to the trash', DIALOG)
  await browser.click(`${DIALOG} button`, 'Remove')
  await noDialog()
  await browser.click('[title="More actions"]')
  await browser.click('[role="menu"] button', 'Trash')
  await browser.shows('4.2 MB in 1 file', DIALOG)
})

it('the load order is sorted, with the reasons, and a plugin that is locked stays', async () => {
  await openPage('load')
  await browser.shows('Requires Lantern Core.esm, which is missing', '.ui-row')
  await browser.click('button', 'Get the rules')
  await browser.shows('fetch the masterlist', DIALOG)
  await browser.click(`${DIALOG} button`, 'Get them')
  await browser.shows('has to load after Better Doors.esp', '.ui-row')
  await browser.shows('Clean it once, then sort again.', '.ui-row')
  await browser.click('button', 'Sort')
  await browser.shows('move Paper Maps.esp from 4 to 2, to load after Demo Base.esm (masterlist)', DIALOG)
  await browser.click(`${DIALOG} button`, 'Sort')
  await browser.shows('Sorted: 2 moves')
  assert.deepEqual((await names()).slice(-4), [
    'Demo Base.esm',
    'Paper Maps.esp',
    'Better Doors.esp',
    'Lantern Patch.esp',
  ])
  await browser.shows('Stays at 3', '.ui-row')
  await browser.click('button', 'Unlock')
  await browser.click(`${DIALOG} button`, 'Unlock')
  await browser.until('there is no rule of the player', () => !document.body.innerText.includes('Your rules'))
})

it('a plugin moves with the keyboard, and is switched off on its page', async () => {
  await openPage('load')
  await browser.shows('Paper Maps.esp', '.ui-row')
  await altUp('plug:Paper Maps.esp')
  await browser.shows('change the place in the Load order of the Profile Demo profile of: Paper Maps.esp', DIALOG)
  await browser.type(`${TAB}${TAB}${TAB}${ENTER}`)
  await browser.until('it moved', () => [
    ...document.querySelectorAll('.ui-row .ui-nm'),
  ].map((one) => one.textContent.trim()).indexOf('Paper Maps.esp') < 4)
  await browser.click('[title="Paper Maps.esp options"]')
  await browser.click('[role="menu"] button', 'Switch it off')
  await browser.shows('make inactive in the Profile Demo profile: Paper Maps.esp', DIALOG)
  await browser.click(`${DIALOG} button`, 'Switch off')
  await browser.shows('4 plugins · 3 enabled')
})

it('a LOD setting is changed, the build runs on while another page is open, and its files are checked', async () => {
  await openPage('far')
  await browser.shows('Not built', 'h1, .ui-lod, body')
  await browser.click('[role="tab"]', 'Settings')
  await browser.click('[role="switch"][aria-label="Trees"]')
  await browser.shows('change output.trees from true to false', DIALOG)
  await browser.click(`${DIALOG} button`, 'Change')
  await browser.until('the switch is off', () => document.querySelector('[role="switch"][aria-label="Trees"]')?.getAttribute('aria-checked') === 'false')
  await browser.click('button', 'Show advanced settings')
  await browser.click('#lod-trees\\.density')
  await browser.type('7')
  await browser.type(ENTER)
  await browser.shows('Refused, nothing was changed', DIALOG)
  await browser.click(`${DIALOG} button`, 'Close')
  await browser.click('[role="tab"]', 'Plugins')
  await browser.shows('Needs Lantern Core.esm, which is not installed', '.ui-row')
  await browser.click('[role="tab"]', 'Build')
  await browser.click('button', 'Build LOD')
  await browser.shows('add it as the Mod Generated LOD (Demo profile)', DIALOG)
  await browser.click(`${DIALOG} button`, 'Build')
  await browser.shows('Building distant land')
  await openPage('load')
  await openPage('far')
  await browser.shows('Up to date')
  await browser.click('button', 'Rebuild…')
  await browser.shows('the LOD looks up to date; when it is, nothing is written', DIALOG)
  await browser.click(`${DIALOG} button`, 'Cancel')
  await noDialog()
  await browser.click('button', 'Check now')
  await browser.shows('312', '.ui-row')
  await openPage('mods')
  await browser.shows('Made by raul', '.ui-row')
})

it('a build that may not use the memory it needs offers the limit that is enough, and goes with it', async () => {
  await openPage('far')
  await browser.click('[role="tab"]', 'Settings')
  await browser.shows('is refused at its start', '.ui-set-row, main')
  await browser.click('#lod-memory_cap_mib')
  await browser.type('1024')
  await browser.type(ENTER)
  await browser.shows('change memory_cap_mib from null to 1024', DIALOG)
  await browser.click(`${DIALOG} button`, 'Change')
  await noDialog()
  await browser.click('[role="tab"]', 'Build')
  await browser.click('button', 'Build LOD')
  await browser.click(`${DIALOG} button`, 'Build')
  await browser.shows('this run needs 5120 MiB of memory', DIALOG)
  await browser.click('[data-test="do-first"]')
  await browser.shows('change memory_cap_mib from 1024 to 5120', DIALOG)
  await browser.click(`${DIALOG} button`, 'Go on')
  await browser.shows('Build the LOD?', DIALOG)
  await browser.click(`${DIALOG} button`, 'Build')
  await browser.shows('Up to date')
  await browser.shows('Counting the memory it needs', '.ui-row')
  await browser.shows('to find the land that nobody sees', '.ui-row')
})

it('Tale of Two Wastelands is looked at, stopped halfway, and goes on', async () => {
  await openPage('mods')
  await browser.shows('Better Doors', '.ui-row')
  await browser.click('[title="More actions"]')
  await browser.click('[role="menu"] button', 'Tale of Two Wastelands')
  await browser.shows('/games/Fallout 3', '.ui-row')
  await browser.click('#ttw-package')
  await browser.type('/downloads/demo.mpi')
  await browser.type(ENTER)
  await browser.shows('Made up for this demo')
  await browser.click('button', 'Install…')
  await browser.shows('which stay as they are', DIALOG)
  await browser.click(`${DIALOG} button`, 'Install')
  await browser.shows('Making the files')
  await browser.click('button', 'Cancel')
  await browser.shows('An install stopped halfway')
  await browser.click('button', 'Go on with it')
  await browser.shows('go on with the install that stopped', DIALOG)
  await browser.click(`${DIALOG} button`, 'Go on')
  await browser.shows('Tale of Two Wastelands 3.4 is in your mods')
})

it('the LOD is built with the keyboard, and a cancel leaves it as it was', async () => {
  await openPage('far')
  await browser.shows('Not built')
  await browser.run(() => document.querySelector<HTMLElement>('[data-test="lod-build"]')?.focus())
  await browser.type(ENTER)
  await browser.shows('Build the LOD?', DIALOG)
  await browser.type(TAB)
  await browser.type(TAB)
  await browser.type(TAB)
  await browser.type(ENTER)
  await browser.shows('Building distant land')
  await browser.click('button', 'Cancel')
  await browser.shows('Not built')
})

it('Home names what is wrong, and the problem is gone when what was missing is installed', async () => {
  await openPage('home')
  await browser.shows('Needs attention', 'main')
  await browser.shows('Lantern Patch.esp', '.ui-row')
  await browser.click('.ui-row button', 'Review')
  await browser.shows('Load order', 'h1')
  await openPage('mods')
  await browser.click('button', 'Install mod')
  await browser.click(`${DIALOG} [role="radio"]`, 'Lantern Core')
  await browser.click(`${DIALOG} button`, 'Next')
  await browser.click(`${DIALOG} button`, 'Install')
  await browser.shows('install the Mod Lantern Core', DIALOG)
  await browser.click(`${DIALOG} button`, 'Install')
  await noDialog()
  await openPage('home')
  await browser.shows('Ready, with warnings', 'main')
})

it('the game is started with the keyboard, and stopped from the top bar', async () => {
  const play = '[data-k="play:"]'
  await openPage('home')
  await browser.shows('142 GB free', '.ui-row')
  await browser.run(() => document.querySelector<HTMLElement>('[data-k="play:"]')?.focus())
  await browser.type(ENTER)
  await browser.shows('start the game with nv-rs and the Profile Demo profile', DIALOG)
  await browser.type(`${TAB}${TAB}${TAB}${ENTER}`)
  await browser.shows('Building the Staging tree', 'main')
  await browser.click(play, 'Stop')
  await browser.shows('Play', play)
  await browser.click(play, 'Play')
  await browser.click(`${DIALOG} button`, 'Play')
  await browser.shows('Last played', 'main')
  await browser.shows('2 minutes', '.ui-row')
})

it('game settings wait for Apply, and are written after the yes', async () => {
  await openPage('game')
  await browser.click('[role="switch"][aria-label="Subtitles"]')
  await browser.shows('Not applied yet', '.ui-setrow')
  await browser.click('button', 'Revert')
  await browser.until('nothing waits', () => !document.body.textContent.includes('Unsaved settings'))
  await browser.run(() => document.querySelector<HTMLElement>('[role="switch"][aria-label="Subtitles"]')?.focus())
  await browser.type(' ')
  await browser.click('button', 'Apply')
  await browser.shows('change subtitles from off to on', DIALOG)
  await browser.click(`${DIALOG} button`, 'Apply')
  await noDialog()
  await browser.until('it is on', () => document.querySelector('[role="switch"][aria-label="Subtitles"]')?.getAttribute('aria-checked') === 'true')
  await browser.click('button', 'Show advanced settings')
  await browser.click('.ui-ini button', 'Fallout.ini')
  await browser.shows('iFrameLimit', '.ui-ini')
})

it('the settings of Raul are changed after the yes, and the looks at once', async () => {
  await openPage('settings')
  await browser.keep('settings')
  await browser.click('[id="loc-game.fallout3"]')
  await browser.type(`/games/Fallout 3${ENTER}`)
  await browser.shows('change game.fallout3 from nothing to /games/Fallout 3', DIALOG)
  await browser.click(`${DIALOG} button`, 'Change')
  await noDialog()
  await browser.click('button', 'Check the key')
  await browser.shows('demo-player', '.ui-row')
  await browser.click('[title="More: remove the key"]')
  await browser.click('[role="menu"] button', 'Remove key')
  await browser.click(`${DIALOG} button`, 'Remove')
  await browser.shows('There is no key', '.ui-row')
  await browser.shows('counts until', '.ui-row')
  await browser.click('[title="More: sign out"]')
  await browser.click('[role="menu"] button', 'Sign out')
  await browser.shows('sign out of Steam', DIALOG)
  await browser.click(`${DIALOG} button`, 'Sign out')
  await noDialog()
  await browser.shows('Sign in to show that you own the game', '.ui-row')
  await browser.click('[role="tab"]', 'More')
  await browser.click('[role="switch"][aria-label="High contrast"]')
  await browser.until('the contrast is high', () => document.documentElement.dataset.hc === '1')
  const is = async (label: string, value: string): Promise<unknown> => browser.until(`${label} is ${value}`, (name, now) =>
    document.querySelector(`[role="switch"][aria-label="${name}"]`)?.getAttribute('aria-checked') === now, label, value)
  for (const [label, line, ok] of [
    ['Back up the lists of a profile before a change', 'backup.automatic: on -> off', 'Turn off'],
    ['Look for a new version when the window opens', 'change the look for updates at the start from true to false', 'Change'],
  ] as const) {
    await is(label, 'true')
    await browser.click(`[role="switch"][aria-label="${label}"]`)
    await browser.shows(line, DIALOG)
    await browser.click(`${DIALOG} button`, 'Cancel')
    await noDialog()
    await is(label, 'true')
    await browser.click(`[role="switch"][aria-label="${label}"]`)
    await browser.click(`${DIALOG} button`, ok)
    await noDialog()
    await is(label, 'false')
  }
  await browser.click('button', 'Rolling')
  await browser.shows('change the engine channel from stable to rolling', DIALOG)
  await browser.click(`${DIALOG} button`, 'Change')
  await browser.shows('Rolling: the newest engine', '.ui-row')
})

/* makes a profile and opens it; its files were never put together */
async function openNew(name: string): Promise<void> {
  const chip = '[data-test="profile-menu"]'
  await browser.click(chip)
  await browser.click('[role="menu"] button', 'New profile')
  await browser.type(name)
  await browser.type(ENTER)
  await browser.shows(`make the empty Profile ${name}`, DIALOG)
  await browser.type(`${TAB}${TAB}${TAB}${ENTER}`)
  await noDialog()
  await browser.click(chip)
  await browser.click('[role="menu"] button', name)
  await browser.click(`${DIALOG} button`, 'Open')
  await noDialog()
}

it('a sort that needs something first offers it, and goes on after the yes', async () => {
  await openNew('Winter')
  await openPage('load')
  await browser.click('button', 'Sort…')
  await browser.shows('the Profile Winter has no Staging tree', DIALOG)
  await browser.keep('first')
  await browser.click(`${DIALOG} button`, 'Build the Staging tree of a Profile')
  await browser.shows('After it you are asked: Sort the load order?', DIALOG)
  await browser.shows('build the Staging tree of the Profile Winter', DIALOG)
  await browser.click(`${DIALOG} button`, 'Go on')
  await browser.shows('Nothing to change: it is like this already.', DIALOG)
  await browser.shows('Sort the load order?', DIALOG)
})

it('a page that needs something first says so in place of its own state', async () => {
  await openNew('Winter')
  await openPage('load')
  await browser.click('button', 'Get the rules')
  await browser.click(`${DIALOG} button`, 'Get them')
  await browser.shows('Something else comes first', '.ui-empty')
  await openPage('far')
  await browser.shows('the Profile Winter has no Staging tree', '.ui-empty')
  await browser.click('[data-test="do-first"]')
  await browser.shows('build the Staging tree of the Profile Winter', DIALOG)
  await browser.click(`${DIALOG} button`, 'Go on')
  await browser.shows('Not built')
  await browser.shows('Build LOD…', '[data-test="lod-build"]')
})
