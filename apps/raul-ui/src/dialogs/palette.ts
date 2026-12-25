// SPDX-License-Identifier: GPL-3.0-only
/* The search in the top bar: what it finds, in which order, and what the page that it opens is told. */
import type { PaletteItem } from '../ui'
import { onMounted, onUnmounted, shallowRef, watch } from 'vue'

/** One thing that can be found. */
export interface Found extends PaletteItem {
  /** More words that find it, such as what a command does. */
  words?: string
  run: () => void
}
/** Whether the search is open. */
export const searching = shallowRef(false)
/* Ctrl K opens and closes it. A dialog that is open is answered first. */
export function useSearchKey(): void {
  function key(ev: KeyboardEvent): void {
    if (!(ev.ctrlKey || ev.metaKey) || ev.altKey || ev.shiftKey || ev.key.toLowerCase() !== 'k') return
    ev.preventDefault()
    searching.value = !searching.value && !document.querySelector('[aria-modal="true"]')
  }
  onMounted(() => document.addEventListener('keydown', key))
  onUnmounted(() => document.removeEventListener('keydown', key))
}

const MOST = 12
/* how well it fits: the start of the name, the start of a word in it, somewhere in it, or in its other words; null when not at all */
function fit(one: Found, q: string): number | null {
  const name = one.label.toLowerCase()
  if (name.startsWith(q)) return 0
  const at = name.indexOf(q)
  if (at > 0) {
    return /[\p{L}\p{N}]/u.test(name[at - 1] ?? '')
      ? 2
      : 1
  }
  return one.words?.toLowerCase().includes(q)
    ? 3
    : null
}
/* the best ones first; those that fit as well stay in their order. Without a text, the first ones. */
export function find(all: Found[], text: string): Found[] {
  const q = text.trim().toLowerCase()
  return all
    .flatMap((one) => {
      const rank = q
        ? fit(one, q)
        : 0
      return rank === null
        ? []
        : [
            { one, rank },
          ]
    })
    .sort((a, b) => a.rank - b.rank)
    .slice(0, MOST)
    .map(({ one }) => one)
}

/** What was found on a page: the page shows it when it opens, and also when it is open already. */
const wanted = shallowRef<{ page: string; name: string } | null>(null)
export function want(page: string, name: string): void {
  wanted.value = { page, name }
}
/* calls show with the name that was searched for on this page, once */
export function useWanted(page: string, show: (name: string) => void): void {
  watch(wanted, (now) => {
    if (now?.page !== page) return
    wanted.value = null
    show(now.name)
  }, { immediate: true })
}
