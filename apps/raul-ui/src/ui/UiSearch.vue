<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The gallery's search field (compact: icon and placeholder, no visible label). v-model holds the text; k is the focus
     key a page can ask to focus after it renders (data-k). wide: the field takes the whole width of its parent, with room
     under it (the palette); grow: it takes the room that is left, to 360px (a list header). In a filter bar or in the list
     tools of a page bar it sizes itself the way that bar needs (see context.ts). -->
<script setup lang="ts">
import { inject } from 'vue'
import { PLACE, toValue } from './context'
import UiIcon from './UiIcon.vue'

withDefaults(defineProps<{
  label: string
  ph?: string | undefined
  k?: string | undefined
  wide?: boolean | undefined
  grow?: boolean | undefined
}>(), { ph: 'Search' })
const q = defineModel<string | undefined>({ default: '' })
const where = inject(PLACE, undefined)
</script>

<template>
  <label class="ui-srch" :class="[{ 'ui-srch-wide': wide, 'ui-srch-grow': grow }, toValue(where) && `ui-srch-in-${toValue(where)}`]">
    <UiIcon name="search" :size="16" /><span class="ui-srch-l">{{ label }}</span>
    <input v-model="q" type="search" :placeholder="ph" :data-k="k">
  </label>
</template>

<style>
.ui-srch {
  display: flex;
  align-items: center;
  gap: var(--ui-gap-m);
  min-width: 240px;
  height: var(--h);
  padding: 0 var(--ui-pad-card);
  border: 1px solid transparent;
  border-radius: 999px;
  background: var(--raise2);
  color: var(--muted);

  &:hover {
    color: var(--text);
  }

  /* the frame shows the focus */
  &:focus-within {
    border-color: var(--accent);
    color: var(--text);
  }

  > .ui-srch-l {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip-path: inset(50%);
    white-space: nowrap;
  }

  > input {
    flex: 1;
    min-width: 0;
    border: 0;
    background: transparent;
    color: var(--text);

    &::placeholder {
      color: var(--muted);
    }

    &:focus-visible {
      outline: 0;
    }
  }

  &.ui-srch-wide {
    width: 100%;
    margin-bottom: var(--ui-gap-m);
  }

  &.ui-srch-grow {
    flex: 1;
    max-width: 360px;
  }

  /* the filter bar: the search takes what the chips and filters leave, between 160 and 360px */
  &.ui-srch-in-fbar {
    flex: 1 1 200px;
    min-width: 160px;
    max-width: 360px;
  }

  &.ui-srch-in-fbar-compact {
    flex: 1 1 0;
    min-width: 0;
    max-width: 360px;
  }

  /* the list tools of a page bar: square above, with a line under it that lights up with the focus */
  &.ui-srch-in-pbar {
    min-width: 240px;
    border-bottom: 2px solid var(--ui-underline);
    border-radius: var(--ui-r-row) var(--ui-r-row) 0 0;

    &:focus-within {
      border-bottom-color: var(--accent);
    }
  }
}
</style>
