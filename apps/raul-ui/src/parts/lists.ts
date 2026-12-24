// SPDX-License-Identifier: GPL-3.0-only
/* A filtered list of the legacy demo as the shared list state: the search, the filter, the drop-downs, the sorted column
   and the paging live in the legacy state (U.fb[key], U.pg[key]), so the rest of the demo reads them; these are the
   values the shared components bind to, and a change goes back through the legacy actions. */
import type { WritableComputedRef } from 'vue'
import type { ListState } from '../ui'
import { computed } from 'vue'
import { act, G, inp, tick } from '../made-up'

export function legacyList(key: string, sort: { s: string; d: 'asc' | 'desc' }): WritableComputedRef<ListState> {
  const read = (): ListState => {
    tick()
    const s = G.fbGet(key, sort)
    return {
      q: s.q ?? '',
      f: s.f ?? 'all',
      x: { ...s.x },
      s: s.s ?? '',
      d: s.d === 'desc'
        ? 'desc'
        : 'asc',
    }
  }
  return computed({
    get: read,
    set: (n) => {
      const o = read()
      if (n.q !== o.q) inp('fbq', n.q, { fb: key })
      else if (n.f !== o.f) act('fbf', `${key}|${n.f}`)
      else if (JSON.stringify(n.x) !== JSON.stringify(o.x)) G.fbSet(key, { x: n.x })
      else if (n.s !== o.s || n.d !== o.d) act('fbSort', `${key}|${n.s}`)
    },
  })
}
/* the paging of a list: the page (from 0) and the rows per page */
export function legacyPaging(key: string): { page: WritableComputedRef<number>; size: WritableComputedRef<number> } {
  const at = (): { p: number; n: number } => {
    tick()
    const pg = G.U.pg ?? (G.U.pg = {})
    return pg[key] ?? (pg[key] = { p: 0, n: 10 })
  }
  return {
    page: computed({
      get: () => at().p,
      set: (i) => act('pgGo', `${key}|${i}`),
    }),
    size: computed({
      get: () => at().n,
      set: (n) => {
        const s = at()
        s.n = n
        s.p = 0
        G.render()
      },
    }),
  }
}
