<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- THE tooltip: one floating box for every [data-tip] element (html and svg), mounted once per app. A short delay on
     pointer enter, none on keyboard focus; hidden on leave, scroll, Escape and press. Kept inside the window at the
     edges; below the target when there is no room above (or data-tipy="b"). Never takes pointer events. -->
<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref } from 'vue'

const text = ref('')
const pos = ref({ left: '0px', top: '0px' })
const box = ref<HTMLElement | null>(null)
let cur: Element | null = null
let timer = 0

function pick(n: EventTarget | null): HTMLElement | SVGElement | null {
  if (!(n instanceof Element)) return null
  const t = n.closest('[data-tip]')
  return t instanceof HTMLElement || t instanceof SVGElement
    ? t
    : null
}
function hide(): void {
  clearTimeout(timer)
  timer = 0
  cur = null
  text.value = ''
}
function place(t: HTMLElement | SVGElement): void {
  text.value = t.dataset.tip ?? ''
  requestAnimationFrame(() => {
    const x = box.value
    if (!x || cur !== t) return
    const r = t.getBoundingClientRect()
    const vw = document.documentElement.clientWidth
    const left = Math.max(8, Math.min(vw - x.offsetWidth - 8, r.left + r.width / 2 - x.offsetWidth / 2))
    let top = r.top - x.offsetHeight - 8
    if (top < 8 || t.dataset.tipy === 'b') top = r.bottom + 8
    pos.value = { left: `${left}px`, top: `${top}px` }
  })
}
function enter(t: HTMLElement | SVGElement, delay: number): void {
  if (t === cur) return
  hide()
  cur = t
  timer = window.setTimeout(() => {
    if (cur === t && document.contains(t)) place(t)
  }, delay)
}
function over(ev: PointerEvent): void {
  if (ev.pointerType === 'touch') return
  const t = pick(ev.target)
  if (!t) {
    if (cur) hide()
    return
  }
  enter(t, text.value ? 0 : 250)
}
function out(ev: PointerEvent): void {
  if (cur && !(ev.relatedTarget instanceof Node && cur.contains(ev.relatedTarget))) hide()
}
function focus(ev: FocusEvent): void {
  const t = pick(ev.target)
  if (t && ev.target instanceof Element && ev.target.matches(':focus-visible')) enter(t, 0)
}
function key(ev: KeyboardEvent): void {
  if (ev.key === 'Escape') hide()
}
onMounted(() => {
  document.addEventListener('pointerover', over)
  document.addEventListener('pointerout', out)
  document.addEventListener('focusin', focus)
  document.addEventListener('focusout', hide)
  document.addEventListener('pointerdown', hide, true)
  document.addEventListener('scroll', hide, true)
  document.addEventListener('keydown', key, true)
})
onBeforeUnmount(() => {
  hide()
  document.removeEventListener('pointerover', over)
  document.removeEventListener('pointerout', out)
  document.removeEventListener('focusin', focus)
  document.removeEventListener('focusout', hide)
  document.removeEventListener('pointerdown', hide, true)
  document.removeEventListener('scroll', hide, true)
  document.removeEventListener('keydown', key, true)
})
</script>

<template>
  <Teleport to="body">
    <div v-show="text" ref="box" class="ui-tiplayer" role="tooltip" :style="{ ...pos, display: text ? 'block' : 'none' }">{{ text }}</div>
  </Teleport>
</template>

<style>
.ui-tiplayer {
  position: fixed;
  z-index: 300;
  display: none;
  max-width: 420px;
  padding: 6px 10px;
  border: 1px solid var(--line);
  border-radius: var(--btn-r);
  background: var(--raise2);
  box-shadow: var(--ui-shadow-tip);
  color: var(--text);
  font-size: 0.82rem;
  pointer-events: none;
}
</style>
