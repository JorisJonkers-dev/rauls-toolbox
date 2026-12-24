// SPDX-License-Identifier: GPL-3.0-only
/* The open collection as data the Collections page draws: what it holds, where each mod stands, what to do next. All of
   it is read from the legacy state (the collection, the profile, the install run); nothing here changes anything. */
import type { ComputedRef } from 'vue'
import type { CollCounts, CollMod, InstallRun, ModList } from '../legacy'
import type { KvItem } from '../ui'
import { computed } from 'vue'
import { G, tick } from '../made-up'

export const TABS: [id: string, label: string][] = [
  ['ov', 'Overview'],
  ['dl', 'To download'],
  ['rd', 'Not installed'],
  ['in', 'Installed'],
  ['ch', 'Installer choices'],
  ['log', 'Run log'],
]

export interface CollRow {
  id: string
  num: number
  state: string
  kind: string
  stateText: string
  name: string
  dim: boolean
  sub: string
  open: boolean
  site: string
  mark: boolean
  /* the Nexus run's own word for this mod while it downloads */
  nx: { kind: string; label: string } | null
  custom: boolean
  /* the profile's own mod, for the switch */
  sw: { on: boolean; label: string; dis: boolean } | null
  installing: boolean
  detail: KvItem[]
  /* the detail's buttons */
  openPage: boolean
  source: boolean
}
export interface CollGroup {
  id: string
  title: string
  open: boolean
  rows: CollRow[]
  chip: { x: number; of: number; verb: string; err: boolean; warn: boolean }
  act: { label: string; act: string; arg: string; icon: string } | null
}
export interface Coll {
  L: ModList
  p: { id: string; name: string }
  c: CollCounts
  mine: InstallRun | null
  tab: string
  running: boolean
  need: boolean
  ttwNo: boolean
  ready: number
  canGo: boolean
  inst: number
  nOn: number
  hand: number
  total: number
  q: string
  filt: string
  showOff: boolean
  filtered: boolean
  groups: CollGroup[]
  none: boolean
  hasNexus: boolean
}

const STATE_TEXT: Record<string, string> = {
  present: 'Present',
  ready: 'Not installed',
  failed: 'Failed',
  asks: 'Asks questions',
  built: 'Built by the Toolbox',
  off: 'Disabled',
}
const STATE_KIND: Record<string, string> = {
  present: 'ok',
  ready: 'ready',
  failed: 'fail',
  asks: 'info',
  built: 'lock',
  off: 'off',
}
/* a mod that is not here yet: to download, or by hand */
export function stateKind(state: string, m: CollMod): string {
  return state === 'missing'
    ? m.src === 'manual'
      ? 'hand'
      : 'dl'
    : STATE_KIND[state] ?? 'off'
}
export function stateText(state: string, m: CollMod): string {
  return state === 'missing'
    ? m.src === 'manual'
      ? 'Manual'
      : 'To download'
    : STATE_TEXT[state] ?? 'Disabled'
}

/* how a Nexus download run words one mod: Queued, a percent, Checking, or the file came damaged */
function nexusWord(k: string): { kind: string; label: string } | null {
  const r = G.nxState().run
  if (!r || !k.startsWith(`${r.list}:`)) return null
  const id = k.slice(r.list.length + 1)
  const i = r.queue.indexOf(id)
  if (i < 0 || r.state === 'done' || i < r.i) return null
  if (i > r.i) return { kind: 'wait', label: 'Queued' }
  if (r.stage === 'bad') return { kind: 'warn', label: 'Damaged, again' }
  if (r.stage === 'check') return { kind: 'run', label: 'Checking' }
  return { kind: 'run', label: `${Math.round(r.p * 100)} %` }
}

function rowOf(L: ModList, m: CollMod, st: string, p: NonNullable<ReturnType<typeof G.P>>): CollRow {
  const k = `${L.id}:${m.id}`
  const w = G.UM.wait[k]
  const run = G.mlRun()
  const W = G.mlWhere(m)
  const pm = st === 'present'
    ? G.mlProfMod(p, m)
    : undefined
  let sub = ''
  let nx: CollRow['nx'] = null
  if (st === 'failed') {
    sub = run?.fail?.[m.id] ?? 'The archive is damaged: it ends too early.'
  } else if (st === 'asks') {
    sub = G.mlRec(m).stale
      ? 'An option the collection recommends is not in this version of the installer.'
      : 'Its install options wait for you.'
  } else if (st === 'missing') {
    nx = nexusWord(k)
    if (!nx && m.src === 'manual') sub = m.how ?? ''
  }
  if (!m.on && st !== 'present') sub ||= `Disabled: ${m.why ?? ''}`
  const detail: KvItem[] = [
    ['Where', `${W?.[0] ?? ''}${m.src === 'url'
      ? ' · checked by its sha256'
      : ''}`],
  ]
  if (m.file) detail.push(['File', m.file, true])
  if (m.size) {
    detail.push([
      'Size',
      G.mlSz(m.size),
    ])
  }
  detail.push(['In the collection', `No. ${m.pos} of ${L.mods.length} · ${L.groups.find((g) => g.id === m.g)?.title ?? 'No group'}`])
  if (m.how) detail.push(['How', m.how])
  if (!m.on) detail.push(['Disabled', m.why ?? ''])
  return {
    id: m.id,
    num: m.pos,
    state: st,
    kind: stateKind(st, m),
    stateText: stateText(st, m),
    name: m.name,
    dim: st === 'present' && !pm?.on,
    /* the line under the name shows for a failed mod and a mod whose page is open */
    sub: st === 'failed' || w
      ? sub
      : '',
    open: !!G.UM.row[k],
    site: W?.[0] ?? '',
    mark: !!(W && m.url),
    nx,
    custom: st === 'present' && !!G.MLS().custom?.[k],
    sw: pm
      ? {
          on: pm.on,
          label: `${pm.on
            ? 'Disable '
            : 'Enable '}${m.name}`,
          dis: run?.state === 'running',
        }
      : null,
    installing: run?.state === 'running',
    detail,
    openPage: st === 'missing' && m.src !== 'manual',
    source: m.src === 'manual' || m.src === 'url',
  }
}

export function useCollection(): ComputedRef<Coll | null> {
  return computed(() => {
    tick()
    const p = G.P()
    const L = G.UM.open
      ? G.mlGet(G.UM.open)
      : undefined
    if (!p || !L) return null
    const c = G.mlCounts(L, p)
    const r = G.mlRun()
    const mine = r && r.list === L.id
      ? r
      : null
    const running = mine?.state === 'running'
    const need = G.mlNeedsTtw(L, p)
    const ready = c.ready - c.failed - c.asks
    const inst = L.mods.filter((m) => c.st.get(m.id) === 'present').map((m) => G.mlProfMod(p, m)).filter((x) => !!x)
    const tab = G.UM.tab || 'ov'
    const q = G.UM.q
    const filt = G.UM.filt
    const filtered = !!q || filt !== 'all'
    if (!filtered) G.UM.gf = {}
    const match = (m: CollMod): boolean => {
      const s = c.st.get(m.id)
      if (!G.UM.showOff && !m.on && s !== 'present') return false
      if (q && !m.name.toLowerCase().includes(q.toLowerCase())) return false
      if (filt === 'ready') return s === 'ready' || s === 'failed' || s === 'asks'
      if (filt === 'missing') return s === 'missing'
      if (filt === 'present') return s === 'present'
      if (filt === 'off') return !m.on && s !== 'present'
      return true
    }
    const rows = tab === 'dl' || tab === 'rd' || tab === 'in'
    const groups: CollGroup[] = rows
      ? (L.groups.length
          ? L.groups
          : [
              { id: '', title: 'Mods' },
            ]).flatMap((g, gi) => {
          const gm = L.mods.filter((m) => (m.g || '') === g.id)
          const vis = gm.filter(match)
          if (filtered && !vis.length) return []
          const gk = G.mlGk(L, g.id)
          /* with no search or filter the fold the person kept wins; a search or filter opens every group, and a click still
             folds one until it ends */
          const open = filtered
            ? G.UM.gf[gk] !== false
            : G.UM.g[gk] === true || (G.UM.g[gk] === undefined && gi === 0)
          const done = gm.filter((m) => c.st.get(m.id) === 'present').length
          const miss = gm.filter((m) => c.st.get(m.id) === 'missing' && m.src !== 'manual').length
          const rd = gm.filter((m) => ['ready', 'asks'].includes(c.st.get(m.id) ?? '')).length
          const fl = gm.filter((m) => c.st.get(m.id) === 'failed').length
          return [
            {
              id: g.id,
              title: g.title,
              open,
              rows: open
                ? vis.map((m) => rowOf(L, m, c.st.get(m.id) ?? 'off', p))
                : [],
              chip: tab === 'dl'
                ? {
                    x: gm.length - miss,
                    of: gm.length,
                    verb: 'downloaded',
                    err: fl > 0,
                    warn: false,
                  }
                : tab === 'rd'
                  ? {
                      x: rd,
                      of: gm.length,
                      verb: 'ready to install',
                      err: false,
                      warn: rd > 0,
                    }
                  : {
                      x: done,
                      of: gm.length,
                      verb: 'installed',
                      err: fl > 0,
                      warn: false,
                    },
              act: running
                ? null
                : tab === 'dl' && miss
                  ? {
                      label: `Download (${miss})`,
                      act: 'mlDl',
                      arg: `g:${g.id}`,
                      icon: 'dl',
                    }
                  : tab === 'rd' && rd
                    ? {
                        label: `Install all (${rd})`,
                        act: 'mlInstall',
                        arg: '',
                        icon: 'box',
                      }
                    : null,
            },
          ]
        })
      : []
    return {
      L,
      p,
      c,
      mine,
      tab,
      running,
      need,
      ttwNo: !G.S.g.ttwInstalled,
      ready,
      canGo: !need && !running && ready > 0,
      inst: inst.length,
      nOn: inst.filter((x) => x.on).length,
      hand: L.mods.filter((m) => m.src === 'manual' && c.st.get(m.id) !== 'present').length,
      total: Math.max(1, c.all - c.built - c.off),
      q,
      filt,
      showOff: G.UM.showOff,
      filtered,
      groups,
      none: rows && filtered && !L.mods.some(match),
      hasNexus: L.mods.some((m) => m.src === 'nexus'),
    }
  })
}
