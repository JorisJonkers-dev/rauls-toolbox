// SPDX-License-Identifier: GPL-3.0-only
/* What the shell components show, read from the legacy state: the sidebar's pages with their dots and spinners, the unsaved-changes bar. The components themselves only draw. */
import type { NavGroup } from './ui/types'
import { G } from './made-up'
import { isBusy, useRun } from './service'

/* the runs that go on while the player looks at another page, by the page that shows them */
const LONG = {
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
} as const

export function navGroups(): NavGroup[] {
  const { U } = G
  const notes = G.NOTES()
  const busy = new Set([
    ...G.runningJobs().map((j) => j.nav),
    ...Object.entries(LONG).filter(([, jobs]) => jobs.some((job) => isBusy(useRun(job).value.phase))).map(([nav]) => nav),
  ])
  return G.NAV.map(([head, items]) => ({
    head,
    items: items.map(([id, label, icon]) => {
      const mine = notes.filter((n) => n.nav === id)
      const sev = mine.some((n) => n.sev === 'err')
        ? 'err'
        : 'warn'
      const word = sev === 'err'
        ? (mine.length === 1
            ? 'problem'
            : 'problems')
        : (mine.length === 1
            ? 'warning'
            : 'warnings')
      return {
        id,
        label,
        icon,
        on: U.page === id || (id === 'mods' && U.page === 'ttw'),
        busy: busy.has(id),
        dot: mine.length
          ? { sev, why: `${mine.length} ${word}: ${mine.map((x) => x.text).join('; ')}` }
          : undefined,
      }
    }),
  }))
}

const VBAR_PAGES = [
  'home',
  'mods',
  'colls',
  'vers',
  'bench',
  'stab',
  'game',
  'pics',
  'load',
  'settings',
  'far',
]
/* the bar for unsaved changes: game settings have their own Apply; elsewhere the profile's pending change */
export function changesBar(): 'profile' | null {
  const { S, U } = G
  const p = G.P()
  if (!p?.pending || !S.wiz.done || !VBAR_PAGES.includes(U.page) || U.vbarGone === p.pending) return null
  return 'profile'
}
