<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The one tab strip: tabs with an optional count and the shared attention dot; Left, Right, Home and End move between
     them. v-model is the current tab id. Two ways to sit: a row of its own with the tab's action on the right (#action, a
     button and a ⋮ at most), or in the page bar (bar), which draws the strip into its own line. -->
<script setup lang="ts">
import { nextTick, ref } from 'vue'
import { providePlace, useArea } from './context'
import UiChip from './UiChip.vue'
import UiDot from './UiDot.vue'

const props = defineProps<{ tabs: Tab[]; bar?: boolean | undefined }>()

providePlace('tabs')
const onPage = useArea() === 'page' && !props.bar

export interface Tab { id: string; label: string; n?: number | undefined; dot?: { sev: 'warn' | 'err'; why: string } | undefined }
const cur = defineModel<string | undefined>({ required: true })
const strip = ref<HTMLElement>()

/* the tab that can be reached with Tab: the current one (the first when none is current) */
function reach(i: number): boolean {
  return props.tabs.some((t) => t.id === cur.value)
    ? props.tabs[i]?.id === cur.value
    : i === 0
}

function key(ev: KeyboardEvent, i: number): void {
  const last = props.tabs.length - 1
  const to = ev.key === 'ArrowRight'
    ? (i >= last
        ? 0
        : i + 1)
    : ev.key === 'ArrowLeft'
      ? (i <= 0
          ? last
          : i - 1)
      : ev.key === 'Home'
        ? 0
        : ev.key === 'End'
          ? last
          : -1
  const next = props.tabs[to]
  if (!next) return
  ev.preventDefault()
  cur.value = next.id
  void nextTick(() => strip.value?.querySelectorAll<HTMLElement>('[role="tab"]')[to]?.focus())
}
</script>

<template>
  <div ref="strip" class="ui-tabs" :class="bar ? 'ui-tabs-bar' : ['ui-tabs-row', { 'ui-tabs-page': onPage }]" role="tablist">
    <button
      v-for="(t, i) in tabs" :key="t.id" type="button" role="tab" class="ui-tab" :aria-selected="t.id === cur" :data-tour="`tab-${t.id}`"
      :tabindex="reach(i) ? 0 : -1" @click="cur = t.id" @keydown="key($event, i)"
    >
      {{ t.label }}<UiChip v-if="t.n !== undefined" :n="t.n" /><UiDot v-if="t.dot" :sev="t.dot.sev" :why="t.dot.why" />
    </button>
    <span v-if="$slots.action" class="ui-tabs-act"><slot name="action" /></span>
  </div>
</template>

<style>
.ui-tabs {
  display: flex;
  gap: 2px;

  /* a row of its own */
  &.ui-tabs-row {
    flex: none;
    align-items: stretch;
    background: var(--bg);
    box-shadow: inset 0 -1px 0 var(--line);
  }

  /* in the page bar the tabs sit on the bar's line */
  &.ui-tabs-bar {
    margin-bottom: -1px;
  }

  /* on an app page the row sticks under the page bar and runs to the edges of the page */
  &.ui-tabs-page {
    position: sticky;
    top: calc(52px - var(--pad));
    z-index: 6;
    margin: 0 calc(-1 * var(--gut, var(--pad)));
    padding: 0 var(--gut, var(--pad));
  }
}

.ui-tab {
  display: inline-flex;
  align-items: center;
  gap: var(--btn-ig);
  height: var(--h);
  padding: 0 var(--ui-gap-l);
  border-bottom: 2px solid transparent;
  border-radius: 0;
  background: none;
  color: var(--muted);

  &:hover {
    color: var(--text);
  }

  &[aria-selected="true"] {
    border-bottom-color: var(--accent);
    color: var(--text);
  }
}

/* the tab's action, at the right end */
.ui-tabs-act {
  display: flex;
  align-self: stretch;
  align-items: center;
  gap: var(--ui-gap-m);
  margin: 0 0 0 auto;
}
</style>
