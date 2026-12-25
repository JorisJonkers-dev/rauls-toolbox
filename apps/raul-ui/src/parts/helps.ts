// SPDX-License-Identifier: GPL-3.0-only
/* The page that helps with a finding of the Doctor, by how its code begins. A finding that is about the copy of the game or the script
   extender has none: Raul changes neither, and the finding says what to do. */

export interface Help { label: string; page: string }
const LOAD: Help = { label: 'Open Load order', page: 'load' }
const MODS: Help = { label: 'Open Installed', page: 'mods' }
const PAGES: [begins: string, help: Help][] = [
  ['loadorder.', LOAD],
  ['mod.', MODS],
  ['profile.mod-', MODS],
  ['meta.', MODS],
  /* the plugins of the script extender are files of mods */
  ['plugin.', MODS],
  ['pe.', MODS],
  [
    'capabilities.',
    { label: 'Open System', page: 'system' },
  ],
]
export function helpFor(code: string): Help | null {
  return PAGES.find(([begins]) => code.startsWith(begins))?.[1] ?? null
}
