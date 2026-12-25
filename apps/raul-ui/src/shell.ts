// SPDX-License-Identifier: GPL-3.0-only
/* What the shell shows around a page: the sidebar with its spinners, and the keys that work on every page. */
import type { NavGroup } from './ui/types'
import { onMounted, onUnmounted } from 'vue'
import { searching } from './dialogs/palette'
import { act, G } from './made-up'
import { step } from './parts/setup/setup'
import { isBusy, useRun } from './service'

/* the runs that go on while the player looks at another page, by the page that shows them */
const LONG: Record<string, Parameters<typeof useRun>[0][]> = {
  far: ['lod_generate'],
  mods: ['ttw_install'],
  home: ['play'],
  colls: [
    'modlist_fill',
    'modlist_install',
    'modlist_fetch',
    'modlist_watch',
  ],
  system: ['engine_update', 'update_download'],
}
/* the pages that are drawn, but that no job answers yet */
const DESIGNS = ['bench', 'stab', 'pics']
export const isDesign = (page: string): boolean => DESIGNS.includes(page)

export function navGroups(): NavGroup[] {
  const { page } = G.U
  return G.NAV.map(([head, items]) => ({
    head,
    items: items.map(([id, label, icon]) => ({
      id,
      label,
      icon,
      on: page === id || (id === 'mods' && page === 'ttw'),
      busy: LONG[id]?.some((job) => isBusy(useRun(job).value.phase)) ?? false,
    })),
  }))
}

/* Ctrl K opens and closes the search, Alt and an arrow go back and forward. Not in the setup, and a dialog that is open is answered
   first. */
export function useKeys(): void {
  function key(ev: KeyboardEvent): void {
    const word = `${ev.ctrlKey || ev.metaKey
      ? 'ctrl '
      : ''}${ev.altKey
      ? 'alt '
      : ''}${ev.shiftKey
      ? 'shift '
      : ''}${ev.key.toLowerCase()}`
    if (step.value || !['ctrl k', 'alt arrowleft', 'alt arrowright'].includes(word)) return
    ev.preventDefault()
    if (word === 'ctrl k' && searching.value) searching.value = false
    if (document.querySelector('[aria-modal="true"]')) return
    if (word === 'ctrl k') {
      searching.value = true
      return
    }
    act(word === 'alt arrowleft'
      ? 'histBack'
      : 'histFwd')
  }
  onMounted(() => document.addEventListener('keydown', key))
  onUnmounted(() => document.removeEventListener('keydown', key))
}
