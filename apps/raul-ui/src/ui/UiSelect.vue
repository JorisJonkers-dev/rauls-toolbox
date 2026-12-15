<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The one drop-down (approved B, hsel): looks like a value with a caret; click or Enter opens the list, ‹ › at its edges
     (on hover and focus) and Left / Right change the value without opening it. The list is UiMenu (the one menu of the
     app): as wide as the drop-down at least, the chosen option ticked; a list over 8 items gets a search field. -->
<script setup lang="ts">
import type { MenuItem, SelectOpt } from './types'
import { computed, inject, ref } from 'vue'
import { PLACE, toValue } from './context'
import UiIcon from './UiIcon.vue'
import UiMenu from './UiMenu.vue'

const p = defineProps<{
  opts: (string | SelectOpt)[]
  label: string
  dis?: boolean | undefined
  /* tour: the data-tour of the drop-down; its options get it with the option text after a dash */
  tour?: string | undefined
}>()
const value = defineModel<string>({ required: true })
const list = computed((): SelectOpt[] => p.opts.map((o) => typeof o === 'string'
  ? { t: o }
  : o))
const cur = computed(() => list.value.findIndex((o) => o.t === value.value))
const items = computed((): MenuItem[] => list.value.flatMap((o, n) => [
  ...(o.g && o.g !== list.value[n - 1]?.g
    ? [
        { head: o.g },
      ]
    : []),
  {
    id: String(n),
    label: o.t,
    sub: o.d,
    chip: o.chip,
    cur: n === cur.value,
    tour: p.tour && `${p.tour}-option-${o.t.toLowerCase().replace(/[^a-z0-9]+/g, '-')}`,
  },
]))
/* a select in a filter bar or a settings page sizes and draws itself the way that place needs (see context.ts) */
const where = inject(PLACE, undefined)
const open = ref(false)
const root = ref<HTMLElement | null>(null)

function step(d: number): void {
  const n = Math.min(list.value.length - 1, Math.max(0, cur.value + d))
  const o = list.value[n]
  if (o && n !== cur.value) value.value = o.t
}
function pick(it: MenuItem): void {
  const o = list.value[Number(it.id)]
  if (o) value.value = o.t
  open.value = false
  root.value?.focus()
}
function close(why: string): void {
  open.value = false
  if (why === 'escape') root.value?.focus()
}
function toggle(): void {
  if (!p.dis) open.value = !open.value
}
function key(ev: KeyboardEvent): void {
  if (ev.target !== root.value) return
  if (ev.key === 'ArrowRight' || ev.key === 'ArrowLeft') {
    ev.preventDefault()
    step(ev.key === 'ArrowRight'
      ? 1
      : -1)
  } else if (ev.key === 'Enter' || ev.key === ' ') {
    ev.preventDefault()
    toggle()
  } else if (ev.key === 'Escape' && open.value) {
    ev.stopPropagation()
    open.value = false
  }
}
</script>

<template>
  <span
    ref="root" class="ui-sel" :data-tour="tour" :class="[{ 'ui-open': open }, toValue(where) && `ui-sel-in-${toValue(where)}`]" :tabindex="dis ? undefined : 0" :role="dis ? undefined : 'combobox'"
    :aria-disabled="dis ? 'true' : undefined" aria-haspopup="listbox" :aria-expanded="open" :aria-label="label"
    @click="toggle" @keydown="key"
  >
    <button type="button" tabindex="-1" class="ui-sel-ar" aria-label="Previous" :disabled="cur <= 0 || dis" @click.stop="step(-1)"><UiIcon name="back" :size="14" /></button>
    <b>{{ value }}</b><span class="ui-sel-car"><UiIcon name="chevd" :size="14" /></span>
    <button
      type="button" tabindex="-1" class="ui-sel-ar" aria-label="Next" :disabled="cur >= list.length - 1 || dis"
      @click.stop="step(1)"
    ><UiIcon name="chev" :size="14" /></button>
    <UiMenu
      v-if="open" :label="label" :items="items" :anchor="root" align="left" listbox
      :search="list.length > 8 ? `Search ${list.length} items` : undefined" @pick="pick" @close="close"
    />
  </span>
</template>

<style>
/* the drop-down: a value with a caret; the arrows at its edges show on hover and focus */
.ui-sel {
  position: relative;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 6px;
  min-width: 190px;
  height: var(--btn-hs);
  padding: 0 var(--btn-pxs);
  border-radius: var(--ui-r-row);
  background: var(--raise2);
  cursor: pointer;

  svg {
    flex: none;
    display: block;
  }

  > b {
    flex: 1;
    overflow: hidden;
    text-align: center;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-weight: 600;
  }

  > .ui-sel-car {
    display: inline-flex;
    align-items: center;
    color: var(--muted);
    font-size: 0;
  }

  > .ui-sel-ar {
    position: absolute;
    top: 0;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 24px;
    height: 100%;
    border-radius: var(--btn-r);
    color: var(--muted);
    opacity: 0;

    &:first-of-type {
      left: 0;
    }

    &:last-of-type {
      right: 0;
    }

    &:hover:not(:disabled) {
      color: var(--text);
      background: var(--hover);
    }
  }

  &:is(:hover, :focus, :focus-within) > .ui-sel-ar:not(:disabled) {
    opacity: 1;
  }

  &:focus-visible {
    outline: 2px solid var(--accent);
  }

  &[aria-disabled="true"] {
    opacity: 0.6;
    cursor: default;
  }

  /* a filter bar: no fill, the value and its caret on the bar; the fill comes back on hover and while open */
  &.ui-sel-in-fbar,
  &.ui-sel-in-fbar-compact {
    min-width: 0;
    max-width: none;
    padding: 0 var(--ui-gap-m);
    justify-content: flex-start;
    gap: 6px;
    background: none;
    color: var(--muted);

    > b {
      flex: none;
      text-align: left;
      font-weight: 500;
    }

    > .ui-sel-ar {
      display: none;
    }

    &:hover,
    &.ui-open {
      background: var(--hover);
      color: var(--text);
    }
  }

  &.ui-sel-in-fbar-compact {
    flex: 0 0 auto;
  }

  /* a settings page: all the drop-downs one width, the value in the regular weight */
  &.ui-sel-in-gset {
    flex: none;
    width: 200px;
    min-width: 200px;

    > b {
      font-weight: 400;
    }

    &[aria-disabled="true"] {
      opacity: 1;
      background: transparent;

      > .ui-sel-car {
        visibility: hidden;
      }
    }
  }
}
</style>
