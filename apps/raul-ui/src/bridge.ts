// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-ui-bridge
/* The state of the shell and of the design pages (mock.ts) as one reactive object, so a component that reads G renders again when an
   action changes it. Nothing here calls the desktop shell or any engine; what is real goes through src/service.

   A click on an element with data-act runs act(data-act, data-arg) through the document's click handler in the components
   that do it. Only the actions in mock.ts run. */
import type { Legacy } from './legacy'
import { nextTick, reactive, ref } from 'vue'
import { createMock } from './mock'

const tickRef = ref(0)
/* read inside a computed or a template to run again after an action */
export const tick = (): number => tickRef.value

export const G: Legacy = reactive<Legacy>(createMock())

/* after each render: the focus a dialog asked for, the top of the page */
export function afterRender(): void {
  const { U } = G
  if (U.focus) {
    const el = document.querySelector<HTMLElement>(`[data-k="${CSS.escape(U.focus)}"]`)
    U.focus = null
    el?.focus()
  }
  if (U.scrollTop) {
    document.querySelector('.mscroll')?.scrollTo({ top: 0 })
    U.scrollTop = false
  }
}

/* the document's click handler: a click on an element with data-act runs that action with its data-arg. Call once, when the page
   starts. */
export function listen(): void {
  document.addEventListener('click', (e) => {
    const target = e.target
    if (!(target instanceof Element)) return
    const el = target.closest<HTMLElement>('[data-act]')
    if (!el || (el instanceof HTMLButtonElement && el.disabled)) return
    act(el.dataset.act ?? '', el.dataset.arg ?? '')
  })
}

/* run a named action of the mock, if it has one; the others do nothing yet */
export function act(name: string, arg = ''): void {
  G.A[name]?.(arg)
  tickRef.value++
  nextTick(afterRender)
}
/* a value that was typed or dragged on a design page: it goes nowhere yet */
export function inp(name: string, value: string, _of: Record<string, string> = {}): void {
  act(name, value)
}
