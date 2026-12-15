<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The gallery's floating action bar. One component for every bar along the bottom: a page's actions, the unsaved-changes bar
     (note). #lead sits on the left (Back), #default on the right; a note sits on the left with its icon. -->
<script setup lang="ts">
import { providePlace } from './context'
import UiIcon from './UiIcon.vue'

const props = defineProps<{
  label: string
  note?: string | undefined
  noteIcon?: string | undefined
  version?: boolean | undefined
  /* above: set when another bar sits at the bottom, so this one rides above it; false puts it at the edge */
  above?: boolean | undefined
}>()

providePlace('bar')
</script>

<template>
  <div
    class="abar ui-abar" :class="{ 'vbar': version, 'ui-abar-above': props.above === true, 'ui-abar-below': props.above === false }"
    role="toolbar" :aria-label="label"
  >
    <span v-if="note" class="ui-abar-note"><UiIcon :name="noteIcon ?? 'edit'" :size="16" /><span>{{ note }}</span></span>
    <template v-if="$slots.lead"><slot name="lead" /><span class="ui-abar-sp" /></template>
    <slot />
  </div>
</template>

<style>
/* the bar floats at the bottom right of the page; the legacy script finds it by abar, and by vbar for the changes bar */
.ui-abar {
  position: absolute;
  right: 20px;
  bottom: 2px;
  z-index: 20;
  display: flex;
  align-items: center;
  box-sizing: border-box;
  gap: var(--ui-gap-m);
  width: max-content;
  max-width: calc(100% - 40px);
  min-height: 48px;
  margin: 0;
  padding: var(--ui-gap-m) var(--ui-gap-l);
  border-radius: var(--ui-r-tile);
  background: var(--raise2);
  box-shadow: var(--ui-shadow-bar);

  [data-hc="1"] & {
    border: 1px solid var(--line);
  }

  &.ui-abar-above {
    bottom: 56px;
  }

  &.ui-abar-below {
    bottom: 2px;
  }
}

.ui-abar-note {
  display: inline-flex;
  flex: 0 1 auto;
  align-items: center;
  gap: var(--ui-gap-m);
  min-width: 0;
  padding: 0 var(--ui-gap-s) 0 0;
  overflow: hidden;
  color: var(--muted);
  font-size: 0.9rem;
  text-overflow: ellipsis;
  white-space: nowrap;

  > span {
    overflow: hidden;
    text-overflow: ellipsis;
  }
}

.ui-abar-sp {
  flex: 1;
}
</style>
