<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- A list of rows without a group around it: the same square rows with dividers that a UiGroup holds. scroll: a list
     that stops growing at 200px (tall: 56vh) and scrolls; spaced: room above and below, for a list between two sentences; label names
     it for a screen reader. Where it sits (a panel, a download run) is a place its parent provides: the rows are then boxes
     with a gap between them. -->
<script setup lang="ts">
import { inject } from 'vue'
import { PLACE, toValue, useArea } from './context'

defineProps<{
  scroll?: boolean | undefined
  tall?: boolean | undefined
  spaced?: boolean | undefined
  /* divided: a line and room above, for a list after another section in a card */
  divided?: boolean | undefined
  label?: string | undefined
}>()
const where = inject(PLACE, undefined)
/* on an app page the rows have no gap whatever the place; in a Setup step they sit apart by space */
const area = useArea()
</script>

<template>
  <div
    class="ui-rows" :class="[{ 'ui-scroll': scroll, 'ui-tall': tall, 'ui-spaced': spaced, 'ui-rows-divided': divided }, toValue(where) && `ui-rows-in-${toValue(where)}`, area && `ui-rows-on-${area}`]"
    :role="label ? 'list' : undefined" :aria-label="label"
  >
    <slot />
  </div>
</template>

<style>
.ui-rows {
  display: flex;
  flex-direction: column;
  gap: 0;

  &.ui-scroll {
    max-height: 200px;
    overflow: auto;
  }

  &.ui-scroll.ui-tall {
    max-height: 56vh;
  }

  &.ui-spaced {
    margin: 10px 0;
  }

  &.ui-rows-divided {
    margin-top: var(--ui-gap-s);
    padding-top: var(--ui-pad-card);
    border-top: 1px solid var(--line);
  }

  /* the rows of a Setup step sit apart by a gap; a list with a place of its own keeps its own gap */
  &.ui-rows-on-setup {
    display: grid;
    gap: var(--ui-gap-m);
  }

  /* the rows of a panel and of a download run are boxes with a gap between them */
  &.ui-rows-in-panel {
    display: grid;
    gap: var(--ui-gap-m);
  }

  &.ui-rows-in-run {
    display: grid;
    gap: var(--ui-gap-s);
  }

  /* on an app page: no gap, a place of its own or not */
  &.ui-rows-on-page {
    gap: 0;
  }

  /* in a dialog the rows keep their own height */
  &.ui-rows-in-dialog > * {
    flex: none;
  }
}
</style>
