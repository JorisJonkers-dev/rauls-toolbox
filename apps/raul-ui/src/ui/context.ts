// SPDX-License-Identifier: GPL-3.0-only
/* Where a component sits changes how it looks, but only the parent knows where it sits. The parent provides that to the
   components in its slots here, and the component turns it into a variant of its own (a class of its own); no parent
   styles the inside of a component it holds. */
import type { InjectionKey, MaybeRefOrGetter } from 'vue'
import { inject, provide, toValue } from 'vue'

/* the places that draw their buttons and tags differently: the floating action bar, the tab row's action, a notice's action,
   the history buttons of the top bar, a list row (open or not), a row's detail, a group header, the chip strip's
   chevrons, the action of an empty picture, a task card Setup's Back and Next, the buttons of a dialog and of the footer (the legacy script finds those two by their classes),
   the two halves of a split run button, a sunk card and the page bar; and the lists that draw their rows their own way: the
   rows of a group, of a panel, of a download run and of the job card; the filter bar (compact or not) and a settings page */
export type Place = 'bar' | 'tabs' | 'notice' | 'nav' | 'row' | 'row-open' | 'group' | 'strip' | 'empty' | 'task' | 'wiznav' | 'dialog' | 'foot' | 'split' | 'sunk' | 'pbar' | 'toast' | 'grouped' | 'panel' | 'run' | 'jobs' | 'fbar' | 'fbar-compact' | 'gset' | 'setup' | 'page' | 'catcard'
export const PLACE: InjectionKey<MaybeRefOrGetter<Place | undefined>> = Symbol('place')

/* Two places stay in force below a nested place, because everything inside them is drawn for them: the page (the scrolling
   area of the app: bars stick to the top, rows sit on the page) and a Setup step (rows apart by
   space, not lines). A panel on a page is still on the page: useArea() */
export type Area = 'page' | 'setup'
export const AREA: InjectionKey<Area> = Symbol('area')

/* the components in this component's slots sit in `place` (or in no place at all with undefined) */
export function providePlace(place: MaybeRefOrGetter<Place | undefined>): void {
  provide(PLACE, place)
  const v = toValue(place)
  if (v === 'page' || v === 'setup') provide(AREA, v)
}

/* the page or the Setup step a component sits in, however many places lie between (undefined: neither) */
export function useArea(): Area | undefined {
  return inject(AREA, undefined)
}
/* the dialogs that are open, the one on top last: only that one hears the keyboard. back: what gets the focus when it closes. */
export interface OpenDialog { id: string; back: Element | null }
export const OPEN_DIALOGS: OpenDialog[] = []
export { toValue }
