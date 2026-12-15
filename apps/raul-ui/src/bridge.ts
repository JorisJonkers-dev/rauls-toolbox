// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-ui-bridge
/* The state the components read and the actions they run. This file is new code, not a port: it stands in for the typed
   service interface of ADR 0052 (Task #63 replaces it). It holds the mock state of mock.ts as one reactive object, so a
   component that reads G renders again when an action changes it. Nothing here calls the desktop shell or any engine.

   A click on an element with data-act runs act(data-act, data-arg) through the document's click handler in the components
   that do it; an input with data-in hands its value to inp(). Both are thin here: only the actions in mock.ts run. */
import type { Legacy } from './legacy'
import { nextTick, reactive, ref } from 'vue'
import { createMock } from './mock'

const tickRef = ref(0)
/* read inside a computed or a template to run again after an action */
export const tick = (): number => tickRef.value

export const G: Legacy = reactive<Legacy>(createMock())

/* after each render: the settings that the page reflects as attributes, the focus a dialog asked for, the top of the page */
export function afterRender(): void {
  const { S, U } = G
  const d = document.documentElement
  d.dataset.hc = S.g.hc ? '1' : '0'
  d.dataset.motion = S.g.motion ? '1' : '0'
  d.dataset.fs = S.g.big ? 'l' : 'm'
  if (U.focus) {
    const el = document.querySelector<HTMLElement>(`[data-k="${CSS.escape(U.focus)}"]`)
    U.focus = null
    el?.focus()
  }
  if (U.scrollTop) {
    document.querySelector('.mscroll,.wiz')?.scrollTo({ top: 0 })
    U.scrollTop = false
  }
}

/* the document's click and input handlers: a click on an element with data-act runs that action with its data-arg, and an
   input with data-in hands its value to that input handler. Call once, when the page starts. */
export function listen(): void {
  document.addEventListener('click', (e) => {
    const target = e.target
    if (!(target instanceof Element)) return
    const el = target.closest<HTMLElement>('[data-act]')
    if (!el || (el instanceof HTMLButtonElement && el.disabled)) return
    act(el.dataset.act ?? '', el.dataset.arg ?? '')
  })
  document.addEventListener('input', (e) => {
    const target = e.target
    if (!(target instanceof HTMLInputElement) || !target.dataset.in) return
    const data: Record<string, string> = {}
    for (const [key, value] of Object.entries(target.dataset)) {
      if (value !== undefined) data[key] = value
    }
    inp(target.dataset.in, target.value, data)
  })
}

/* run a named action of the mock, if it has one; the others do nothing yet */
export function act(name: string, arg = ''): void {
  G.A[name]?.(arg)
  tickRef.value++
  nextTick(afterRender)
}

/* hand a typed value to a named input handler of the mock, if it has one; data is what the handler reads from the
   element's data attributes */
export function inp(name: string, value: string, data: Record<string, string> = {}): void {
  const el = document.createElement('input')
  Object.assign(el.dataset, data)
  G.IN[name]?.(value, el)
  tickRef.value++
  nextTick(afterRender)
}
