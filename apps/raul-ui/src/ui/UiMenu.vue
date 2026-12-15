<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The one menu of the app: the ⋮ and profile menus, the run settings, the lists of the drop-downs. Headings,
     separators and items; an item with cur is a radio item. With an anchor (the element that opened it) it floats next to
     it inside the window: under it, aligned to its right edge (align left: to its left edge), above it when there is no
     room below, never outside the window. Without an anchor it sits where it is written (the gallery). An item with
     act runs that legacy action through the document's click handler; a pick also emits pick with the item.
     listbox: the list of a drop-down (options, the chosen one ticked, as wide as the anchor); search: a field that filters
     the items. Up, Down, Home and End move between the items, Escape and Tab emit close; so does a press outside. -->
<script setup lang="ts">
import type { CSSProperties } from 'vue'
import type { MenuItem } from './types'
import { computed, nextTick, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import UiIcon from './UiIcon.vue'

const p = withDefaults(defineProps<{
  label: string
  items: MenuItem[]
  anchor?: HTMLElement | null | undefined
  align?: 'left' | 'right' | undefined
  listbox?: boolean | undefined
  search?: string | undefined
}>(), { align: 'right' })
const emit = defineEmits<{ pick: [item: MenuItem]; close: [why: 'escape' | 'tab' | 'outside'] }>()
const root = ref<HTMLElement | null>(null)
const field = ref<HTMLInputElement | null>(null)
const q = ref('')
const pos = ref<CSSProperties>({ left: '0', top: '0', visibility: 'hidden' })
/* the window of the app, when it shows (the gallery has none): the menu floats inside it, in its own pixels */
const win = document.getElementById('win')?.offsetWidth
  ? document.getElementById('win')
  : null
const host = win ?? 'body'

const shown = computed(() => {
  const w = q.value.trim().toLowerCase()
  return w
    ? p.items.filter((it) => !it.head && !it.sep && it.label?.toLowerCase().includes(w))
    : p.items
})
const empty = computed(() => !shown.value.some((it) => !it.head && !it.sep))

/* the window the app lives in is scaled and the menu is placed inside it: measure in its own pixels */
function place(): void {
  const el = root.value
  const a = p.anchor
  if (!el || !a) return
  const win = document.getElementById('win')
  const wr = win?.getBoundingClientRect()
  const scale = win && wr && win.offsetWidth > 0
    ? wr.width / win.offsetWidth
    : 1
  const [ox, oy, W, H] = win && wr && win.offsetWidth > 0
    ? [
        wr.left,
        wr.top,
        win.offsetWidth,
        win.offsetHeight,
      ]
    : [0, 0, innerWidth, innerHeight]
  const b = a.getBoundingClientRect()
  const r = {
    left: (b.left - ox) / scale,
    right: (b.right - ox) / scale,
    top: (b.top - oy) / scale,
    bottom: (b.bottom - oy) / scale,
  }
  const wide = p.listbox
    ? Math.round(r.right - r.left)
    : 0
  el.style.minWidth = wide
    ? `${wide}px`
    : ''
  const mw = el.offsetWidth
  const mh = el.offsetHeight
  const left = Math.max(8, Math.min(p.align === 'left'
    ? r.left
    : r.right - mw, W - mw - 8))
  let top = r.bottom + 6
  if (top + mh > H - 8) top = Math.max(8, r.top - mh - 6)
  pos.value = { left: `${left}px`, top: `${top}px` }
}
function buttons(): HTMLElement[] {
  return [
    ...root.value?.querySelectorAll<HTMLElement>('.ui-mi:not(:disabled)') ?? [],
  ]
}
function focusFirst(): void {
  if (p.search) {
    field.value?.focus()
    return
  }
  const all = buttons()
  /* a menu starts on its first item, a list on the chosen option */
  ;(p.listbox
    ? all.find((b) => b.getAttribute('aria-selected') === 'true') ?? all[0]
    : all[0])?.focus()
}
function key(ev: KeyboardEvent): void {
  if (ev.key === 'Escape') {
    ev.stopPropagation()
    emit('close', 'escape')
  } else if (ev.key === 'Tab') {
    emit('close', 'tab')
  } else if (['ArrowDown', 'ArrowUp', 'Home', 'End'].includes(ev.key)) {
    ev.preventDefault()
    ev.stopPropagation()
    const all = buttons()
    const f = document.activeElement
    const i = f instanceof HTMLElement
      ? all.indexOf(f)
      : -1
    const n = ev.key === 'Home'
      ? 0
      : ev.key === 'End'
        ? all.length - 1
        : ev.key === 'ArrowDown'
          ? (i + 1) % all.length
          : (i < 0
              ? all.length - 1
              : (i - 1 + all.length) % all.length)
    all[n]?.focus()
  }
}
function outside(ev: PointerEvent): void {
  const t = ev.target
  if (t instanceof Node && !root.value?.contains(t) && !p.anchor?.contains(t)) emit('close', 'outside')
}
onMounted(() => {
  if (!p.anchor) return
  document.addEventListener('pointerdown', outside, true)
  nextTick(() => {
    place()
    /* the menu is hidden until it has its place: a hidden control takes no focus */
    nextTick(focusFirst)
  })
})
onBeforeUnmount(() => document.removeEventListener('pointerdown', outside, true))
watch(() => [p.items, q.value, p.anchor], () => nextTick(place))
</script>

<template>
  <Teleport :to="host" :disabled="!anchor">
    <div
      ref="root" class="ui-menu" :class="{ 'ui-float': !!anchor, 'ui-list': listbox }" :role="listbox ? 'listbox' : 'menu'"
      :aria-label="label" :style="anchor ? pos : undefined" @keydown="key"
    >
      <div v-if="search" class="ui-mq">
        <UiIcon name="search" :size="14" />
        <input ref="field" v-model="q" type="search" :placeholder="search" aria-label="Search the list">
      </div>
      <template v-for="(it, i) in shown" :key="i">
        <div v-if="it.head" class="ui-mh">{{ it.head }}</div>
        <div v-else-if="it.sep" class="ui-msep" />
        <button
          v-else type="button" class="ui-mi" :class="{ 'ui-mi-danger': it.danger, 'ui-mi-on': it.cur }"
          :role="listbox ? 'option' : it.cur === undefined ? 'menuitem' : 'menuitemradio'"
          :aria-selected="listbox ? !!it.cur : undefined"
          :aria-checked="!listbox && it.cur !== undefined ? !!it.cur : undefined"
          :data-act="it.act" :data-arg="it.act ? it.arg ?? '' : undefined" :data-tour="it.tour" :disabled="it.dis" :title="it.title"
          @click="emit('pick', it)"
        >
          <UiIcon v-if="it.icon" :name="it.icon" :size="16" />
          <span class="ui-mt">
            <span class="ui-ml">{{ it.label }}</span><span v-if="it.sub" class="ui-ms">{{ it.sub }}</span>
          </span>
          <em v-if="it.chip" class="ui-mc">{{ it.chip }}</em>
          <span v-if="it.note" class="ui-mn">{{ it.note }}</span>
          <UiIcon v-if="listbox && it.cur" class="ui-mk" name="check" :size="14" />
        </button>
      </template>
      <div v-if="search && empty" class="ui-mz">No match</div>
    </div>
  </Teleport>
</template>

<style>
.ui-menu {
  background: var(--raise2);
  border-radius: var(--ui-r-card);
  padding: 6px;
  min-width: 220px;
  max-height: 360px;
  overflow: auto;
  box-shadow: var(--ui-shadow-float);
  animation: ui-menu-pop 0.12s ease-out;

  &.ui-float {
    position: fixed;
    z-index: 50;
  }

  &.ui-list {
    min-width: 0;
    max-width: 420px;
    padding: var(--ui-gap-s);
  }
}

@keyframes ui-menu-pop {
  from {
    opacity: 0;
    transform: scale(0.97);
  }

  to {
    opacity: 1;
    transform: none;
  }
}

.ui-mi {
  display: flex;
  align-items: center;
  gap: 10px;
  width: 100%;
  height: 38px;
  padding: 0 12px;
  border: 0;
  border-radius: var(--ui-r-row);
  background: none;
  color: inherit;
  font: inherit;
  text-align: left;
  white-space: nowrap;
  cursor: pointer;

  &:hover:not(:disabled),
  &:focus-visible {
    background: var(--sel);
    outline: none;
  }

  &:disabled {
    color: var(--muted);
    cursor: default;
  }

  &.ui-mi-danger {
    color: var(--err);
  }

  /* the chosen item of a radio group has its icon in the accent */
  &.ui-mi-on > svg:first-child {
    color: var(--accent);
  }

  > svg {
    flex: none;
  }
}

.ui-list .ui-mi {
  height: auto;
  min-height: var(--hsm);
  padding: var(--ui-gap-s) 10px;
  gap: var(--ui-gap-m);

  &.ui-mi-on {
    background: var(--sel);
    color: var(--accent);
    font-weight: 600;
  }
}

.ui-mt {
  display: flex;
  flex: 1;
  flex-direction: column;
  min-width: 0;
}

.ui-ml {
  overflow: hidden;
  text-overflow: ellipsis;
}

.ui-ms {
  overflow: hidden;
  color: var(--muted);
  font-size: 0.76rem;
  font-weight: 400;
  text-overflow: ellipsis;
}

.ui-mc {
  padding: 0 8px;
  border-radius: 999px;
  background: var(--raise2);
  color: var(--muted);
  font-size: 0.75rem;
  font-style: normal;
  line-height: 18px;
}

.ui-mi.ui-mi-on .ui-mc {
  background: color-mix(in srgb, var(--accent) 22%, transparent);
  color: var(--accent);
}

.ui-mn {
  margin-left: auto;
  padding-left: 12px;
  color: var(--muted);
  font-size: 0.8rem;
}

.ui-mk {
  color: var(--accent);
}

.ui-mh {
  padding: 8px 12px 4px;
  color: var(--muted);
  font-size: 0.74rem;
  font-weight: 700;
  letter-spacing: 0.08em;
  text-transform: uppercase;
}

.ui-msep {
  height: 1px;
  margin: 6px 8px;
  background: var(--line);
}

.ui-mq {
  position: sticky;
  top: 0;
  display: flex;
  align-items: center;
  gap: var(--ui-gap-m);
  padding: 0 8px 6px;
  background: var(--raise2);
  color: var(--muted);

  input {
    flex: 1;
    min-width: 0;
    height: 30px;
    padding: 0 10px;
    border: 1px solid var(--line);
    border-radius: var(--ui-r-row);
    background: var(--sunk);
    color: var(--text);
  }
}

.ui-mz {
  padding: 10px 12px;
  color: var(--muted);
}
</style>
