// SPDX-License-Identifier: GPL-3.0-only
/* Moving the rows and groups of a list: by the handle with the pointer, or with Alt+Up and Alt+Down on the name. The rows say what
   moves (data-grip, data-move and data-id, which UiRow and UiGroup set from their reorder), and where something can land: above
   (data-drop) or below (data-drop-end) an element. The page draws the line at the place, and makes the change. */
import type { Reactive } from 'vue'
import { onBeforeUnmount, onMounted, reactive } from 'vue'

export interface Drag {
  /** What moves; empty when nothing does. */
  kind: string
  id: string
  /** Where the pointer is, in the pixels of the window. */
  x: number
  y: number
  /** Where it would land: the value of data-drop or data-drop-end. */
  to: string | null
  /** Whether that is the end of a list. */
  end: boolean
}
const FAR = 5
const EDGE = 48

export function useDrag(land: (kind: string, id: string, to: string, end: boolean) => void, step: (kind: string, id: string, by: -1 | 1) => void): Reactive<Drag> {
  const drag = reactive<Drag>({
    kind: '',
    id: '',
    x: 0,
    y: 0,
    to: null,
    end: false,
  })
  let from: { kind: string; id: string; x: number; y: number } | null = null
  function stop(): void {
    from = null
    drag.kind = ''
    drag.to = null
  }
  function down(ev: PointerEvent): void {
    const grip = ev.target instanceof Element
      ? ev.target.closest<HTMLElement>('[data-grip]')
      : null
    if (ev.button !== 0 || !grip?.dataset.grip || !grip.dataset.id) return
    ev.preventDefault()
    from = {
      kind: grip.dataset.grip,
      id: grip.dataset.id,
      x: ev.clientX,
      y: ev.clientY,
    }
  }
  function move(ev: PointerEvent): void {
    if (!from) return
    if (!drag.kind && Math.hypot(ev.clientX - from.x, ev.clientY - from.y) < FAR) return
    drag.kind = from.kind
    drag.id = from.id
    /* the window of the app may be drawn smaller than it is (the site) */
    const win = document.getElementById('win')
    const box = win?.getBoundingClientRect()
    const scale = win && box?.width
      ? box.width / win.offsetWidth
      : 1
    drag.x = (ev.clientX - (box?.left ?? 0)) / scale
    drag.y = (ev.clientY - (box?.top ?? 0)) / scale
    let near = Infinity
    for (const el of document.querySelectorAll<HTMLElement>(`[data-drop-kind="${CSS.escape(from.kind)}"]`)) {
      const { top, bottom } = el.getBoundingClientRect()
      const { drop, dropEnd } = el.dataset
      for (const [to, y, end] of [
        [drop, top, false],
        [dropEnd, bottom, true],
      ] as const) {
        if (to === undefined || Math.abs(y - ev.clientY) >= near) continue
        near = Math.abs(y - ev.clientY)
        drag.to = to
        drag.end = end
      }
    }
    const list = document.querySelector('.mscroll')
    const edges = list?.getBoundingClientRect()
    if (edges && ev.clientY < edges.top + EDGE) list?.scrollBy(0, -EDGE / 4)
    if (edges && ev.clientY > edges.bottom - EDGE) list?.scrollBy(0, EDGE / 4)
  }
  function up(): void {
    const { kind, id, to, end } = drag
    stop()
    if (kind && to !== null) land(kind, id, to, end)
  }
  function key(ev: KeyboardEvent): void {
    if (ev.key === 'Escape' && from) {
      ev.stopPropagation()
      stop()
      return
    }
    if (!ev.altKey || (ev.key !== 'ArrowUp' && ev.key !== 'ArrowDown') || !(ev.target instanceof HTMLElement)) return
    const { move: kind, id } = ev.target.dataset
    if (!kind || !id) return
    ev.preventDefault()
    step(kind, id, ev.key === 'ArrowUp'
      ? -1
      : 1)
  }
  onMounted(() => {
    document.addEventListener('pointerdown', down)
    document.addEventListener('pointermove', move)
    document.addEventListener('pointerup', up)
    document.addEventListener('pointercancel', stop)
    document.addEventListener('keydown', key, true)
  })
  onBeforeUnmount(() => {
    document.removeEventListener('pointerdown', down)
    document.removeEventListener('pointermove', move)
    document.removeEventListener('pointerup', up)
    document.removeEventListener('pointercancel', stop)
    document.removeEventListener('keydown', key, true)
  })
  return drag
}
