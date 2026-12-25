// SPDX-License-Identifier: GPL-3.0-only
/* THE row grid. One list of parts decides the columns of a list: its group header, its column header row and every row in
   it use the same grid, so handle, number, name, tags, meta, bar, actions, switch, menu and fold line up. A UiGroup
   provides its parts to the rows inside it; a row outside a group uses its own. */
import type { InjectionKey } from 'vue'

export interface RowParts {
  grip?: boolean | undefined
  num?: boolean | undefined
  /* lead: the width of the leading icon column */
  lead?: string | undefined
  /* tags: the width of the tags column */
  tags?: string | undefined
  /* meta: the width of each meta column */
  meta?: string[] | undefined
  bar?: string | undefined
  acts?: string | undefined
  sw?: boolean | undefined
  menu?: boolean | undefined
  chev?: boolean | undefined
}
export type Part = 'grip' | 'num' | 'lead' | 'name' | 'tags' | 'bar' | 'acts' | 'sw' | 'menu' | 'chev'
export interface Grid {
  template: string
  /* the 1-based column of each part the grid has */
  col: Partial<Record<Part, number>>
  /* the 1-based column of each meta column */
  meta: number[]
  count: number
}

/* the status rows of a Setup step: a leading status icon, the status at the end, and room for one action (Try again) */
export const STEP_ROW: RowParts = {
  lead: '24px',
  meta: ['max-content'],
  acts: 'max-content',
}

export const ROW_PARTS: InjectionKey<() => RowParts> = Symbol('row parts')

/* In a narrow window the name keeps enough to know it by, and the columns with a width of their own give up some of theirs. */
const NAME = 'minmax(120px,1fr)'
function upTo(width: string): string {
  return width.endsWith('px')
    ? `minmax(0,${width})`
    : width
}

export function rowGrid(p: RowParts): Grid {
  const w: string[] = []
  const col: Partial<Record<Part, number>> = {}
  const add = (part: Part, width: string): void => {
    w.push(width)
    col[part] = w.length
  }
  if (p.grip) add('grip', '16px')
  if (p.num) add('num', '30px')
  if (p.lead) add('lead', p.lead)
  add('name', NAME)
  if (p.tags) add('tags', upTo(p.tags))
  const meta = (p.meta ?? []).map((m) => {
    w.push(upTo(m))
    return w.length
  })
  if (p.bar) add('bar', p.bar)
  if (p.acts) add('acts', p.acts)
  if (p.sw) add('sw', '48px')
  if (p.menu) add('menu', '32px')
  if (p.chev) add('chev', '28px')
  return {
    template: w.join(' '),
    col,
    meta,
    count: w.length,
  }
}
