// SPDX-License-Identifier: GPL-3.0-only
/* The one hook the public site's guided tour (site/tour.js) reads: `window.__raulTour.snapshot()` returns what the demo
   shows as plain data (a copy; nothing in it is live), and the tour ticks its steps from it. The hook only reads: it
   changes no state and runs no action. The tour finds the elements to highlight by their `data-tour` attribute, never by
   a class; a `data-tour` on a component says "the guided tour points here", so keep it when restyling or moving one.
   The state is the mock of bridge.ts (S, U, P()), so a field here is a read of one of those. */
import { G } from './made-up'
import { useRun } from './service'

/* the default Game settings of the demo, to tell a changed option from an untouched one */
const GS_DEFAULT = {
  res: '1920 × 1080',
  cap: '60',
  up: 'Off',
  look: 'Original',
  vsync: true,
}

/* a field of the state by name, read from the mock of bridge.ts (a read only, as the hook promises) */
function legacy(name: string): unknown {
  return Reflect.get(G, name)
}

/* two things the demo does not keep in its state: a size tip about a shared LOD was pointed at, and the regenerate button
   of the generated LOD row was pressed. Both are found by their data-tour. */
const seen = { share: false, regen: false }
function watch(): void {
  const on = (type: string, tour: string, flag: keyof typeof seen): void => {
    document.addEventListener(type, (e) => {
      if (e.target instanceof Element && e.target.closest(`[data-tour="${tour}"]`)) seen[flag] = true
    }, true)
  }
  on('mouseover', 'shared-size', 'share')
  on('focusin', 'shared-size', 'share')
  on('click', 'managed-lod-regen', 'regen')
}

export interface TourSnapshot {
  wiz: boolean
  wizTtw: string | null
  wizMods: boolean
  page: string
  active: string
  pid: string
  menu: boolean
  menuId: string | null
  dlg: string | null
  dlgK: string | null
  dlgStep: string | null
  groups: string[]
  on: string
  pending: boolean
  sorted: number
  builtAt: number
  stab: number
  bench: number
  picPlace: string | null
  preview: boolean
  managed: boolean
  lodRegen: boolean
  ttwp: string
  versSort: string | null
  vshare: boolean
  vers: number
  mine: number
  nxc: number
  picAB: string
  gsChanged: boolean
  gsWin: string | null
  gsCapSet: boolean
  gsIni: number
  lastCheck: number
  docRun: number
  tbVer: string | null
  engine: string | null
}

/* the legacy state is plain data of no declared shape here: read it through these, which never throw */
function rec(x: unknown): Record<string, unknown> {
  return typeof x === 'object' && x !== null
    ? Object.fromEntries(Object.entries(x))
    : {}
}
function list(x: unknown): unknown[] {
  return Array.isArray(x)
    ? x
    : []
}
function str(x: unknown): string | null {
  return typeof x === 'string'
    ? x
    : null
}
function num(x: unknown): number {
  return typeof x === 'number'
    ? x
    : 0
}

function snapshot(): TourSnapshot | null {
  const S = rec(legacy('S'))
  const U = rec(legacy('U'))
  const P = legacy('P')
  const fbGet = legacy('fbGet')
  const hasMods = legacy('wizHasMods')
  if (!S.wiz || !U.page || typeof P !== 'function' || typeof fbGet !== 'function') return null
  const wiz = rec(S.wiz)
  const g = rec(S.g)
  const p = rec(P())
  const profiles = list(S.profiles).map(rec)
  const sum = (f: (x: Record<string, unknown>) => number): number => profiles.reduce((n, x) => n + f(x), 0)
  const gs = g.gs
    ? rec(g.gs)
    : null
  const mine = list(rec(g.ml).mine).map(rec)
  const menu = U.menu
    ? rec(U.menu)
    : null
  const dlg = U.dlg
    ? rec(U.dlg)
    : null
  return {
    wiz: !!wiz.done,
    wizTtw: str(wiz.ttw),
    wizMods: num(wiz.step) >= 6 && typeof hasMods === 'function' && !!hasMods(S.wiz),
    page: str(U.page) ?? '',
    active: str(S.active) ?? '',
    pid: str(p.id) ?? '',
    menu: !!menu,
    menuId: str(menu?.id),
    dlg: str(dlg?.t),
    dlgK: str(dlg?.k),
    dlgStep: str(dlg?.step),
    groups: list(p.groups).map((x) => str(rec(x).id) ?? ''),
    on: list(p.mods).map(rec).filter((m) => m.on).map((m) => str(m.id) ?? '').join(','),
    pending: !!p.pending,
    sorted: sum((x) => list(x.events).filter((e) => rec(e).label === 'Load order sorted').length),
    builtAt: Math.max(0, ...profiles.map((x) => num(rec(rec(x.far).built).t))),
    stab: sum((x) => list(x.stab).length),
    bench: sum((x) => list(x.bench).length),
    picPlace: str(U.picPlace),
    preview: !!U.sortPrev,
    managed: !!rec(U.secs).managed,
    lodRegen: seen.regen,
    ttwp: profiles.map((x) => JSON.stringify(x.ttwParts ?? {})).join('|'),
    versSort: str(rec(fbGet('vers', { s: 't', d: 'desc' })).s),
    vshare: seen.share,
    vers: sum((x) => list(x.versions).length),
    mine: mine.filter((l) => !l.nexus).length,
    nxc: mine.filter((l) => l.nexus).length,
    picAB: JSON.stringify([U.picA, U.picB]),
    gsChanged: !!gs && JSON.stringify(gs) !== JSON.stringify(GS_DEFAULT),
    gsWin: gs
      ? str(gs.win)
      : null,
    gsCapSet: !!gs && gs.cap !== undefined && String(gs.cap) !== GS_DEFAULT.cap,
    gsIni: Object.keys(rec(gs?.ini)).length + Object.keys(rec(gs?.raw)).length,
    lastCheck: num(g.lastCheck),
    docRun: useRun('doctor').value.endedAt ?? 0,
    tbVer: str(g.tbVer),
    engine: str(g.engine),
  }
}

export function installTour(): void {
  watch()
  Reflect.set(window, '__raulTour', Object.freeze({ snapshot }))
}
