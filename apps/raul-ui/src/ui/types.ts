// SPDX-License-Identifier: GPL-3.0-only
/* shared prop types of the component set */
export interface JobItem { name: string; meta?: string | undefined }
export interface MenuItem {
  head?: string | undefined
  sep?: boolean | undefined
  label?: string | undefined
  icon?: string | undefined
  act?: string | undefined
  arg?: string | undefined
  dis?: boolean | undefined
  cur?: boolean | undefined
  danger?: boolean | undefined
  note?: string | undefined
  title?: string | undefined
  /* a second line under the label, and a chip after it (the choices of a list) */
  sub?: string | undefined
  chip?: string | undefined
  /* what the owner of the menu maps a pick back to (the index of a choice) */
  id?: string | undefined
  run?: (() => void) | undefined
  /* the name the guided tour (site/tour.js) finds this item by: its data-tour */
  tour?: string | undefined
}
export interface NavItem { id: string; label: string; icon: string; on?: boolean | undefined; busy?: boolean | undefined; dot?: { sev: 'warn' | 'err'; why: string } | undefined }
export interface NavGroup { head: string; items: NavItem[] }
/* one segment of a bar: its kind (ok, ready, hitch or skip, fail, miss), its size in the bar's total, and a label for the tooltip */
export type BarSeg = [kind: string, size: number, label?: string]
/* the time bar of a job: the caller writes the texts (time.ts has the formats) */
export interface TimeBar {
  label?: string | undefined
  segs?: BarSeg[] | undefined
  total?: number | undefined
  pct?: number | undefined
  left?: string | undefined
  centre?: string | undefined
  right?: string | undefined
  counts?: [icon: string, count: number, label: string, cls?: string][] | undefined
  incomplete?: boolean | undefined
  ind?: boolean | undefined
  /* skipLabel: what the warn segment counts in the legend (default skipped); empty leaves it out, the counts say it */
  skipLabel?: string | undefined
}
/* one choice of a drop-down: its text, a chip after it, a detail line under it, and the heading of its group */
export interface SelectOpt { t: string; chip?: string | undefined; d?: string | undefined; g?: string | undefined }
/* the state of a filtered list: search text, filter chip, drop-down filters, sorted column and direction */
export interface ListState { q: string; f: string; x: Record<string, string>; s: string; d: 'asc' | 'desc' }
/* a row of the search-or-go-to box: its icon, its text and what it is */
export interface PaletteItem { icon: string; label: string; kind: string }

/* a stat tile: label, value, the tone of the value (or of its icon) and the icon */
export type StatTile = [label: string, value: string | number, tone?: 'ok' | 'warn' | 'err' | 'muted' | '', icon?: string]
