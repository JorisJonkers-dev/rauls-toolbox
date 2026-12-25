// SPDX-License-Identifier: GPL-3.0-only
/* What the shell components show, read from the legacy state: the sidebar's pages with their dots and spinners, the Play
   button, the unsaved-changes bar. The components themselves only draw. */
import type { NavGroup } from './ui/types'
import { G } from './made-up'
import { isBusy, useRun } from './service'

/* the runs that go on while the player looks at another page, by the page that shows them */
const LONG = { far: 'lod_generate', mods: 'ttw_install' } as const

export function navGroups(): NavGroup[] {
  const { U } = G
  const notes = G.NOTES()
  const busy = new Set([
    ...G.runningJobs().map((j) => j.nav),
    ...Object.entries(LONG).filter(([, job]) => isBusy(useRun(job).value.phase)).map(([nav]) => nav),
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

export interface PlayButton { label: string; kind: 'primary' | 'sec'; icon: string; act?: string | undefined; busy?: boolean; dis?: boolean; title?: string | undefined }
/* Play is a plain primary button; Checking and Starting put the spinner in place of its icon, Stop is a secondary button */
export function playButton(): PlayButton {
  const { U } = G
  const pl = U.play
  if (U.run) {
    return {
      label: `Stop · ${G.hm(G.sinceMins(U.run.start))}`,
      kind: 'sec',
      icon: 'stop',
      act: 'stopGame',
    }
  }
  if (pl?.state === 'starting') {
    return {
      label: 'Starting…',
      kind: 'primary',
      icon: 'play',
      busy: true,
      dis: true,
    }
  }
  if (pl?.state === 'checking') {
    const n = pl.list?.length ?? 0
    return {
      label: `Checking ${Math.min((pl.i ?? 0) + 1, n)}/${n}`,
      kind: 'primary',
      icon: 'play',
      busy: true,
      dis: true,
    }
  }
  if (pl?.state === 'warned') {
    return {
      label: 'Play anyway',
      kind: 'primary',
      icon: 'play',
      act: 'playAnyway',
      title: 'Starts the game with the warnings shown',
    }
  }
  if (pl?.state === 'blocked') {
    return {
      label: 'Play',
      kind: 'primary',
      icon: 'play',
      dis: true,
      title: pl.why ?? 'Cannot start',
    }
  }
  return {
    label: 'Play',
    kind: 'primary',
    icon: 'play',
    act: 'play',
    title: 'Checks this profile, then starts the game',
  }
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
export function changesBar(): 'game' | 'profile' | null {
  const { S, U } = G
  if (U.page === 'game' && U.gsDraft) return 'game'
  const p = G.P()
  if (!p?.pending || !S.wiz.done || !VBAR_PAGES.includes(U.page) || U.vbarGone === p.pending) return null
  return 'profile'
}
