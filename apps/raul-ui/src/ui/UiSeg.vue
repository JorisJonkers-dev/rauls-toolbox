<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The gallery's segmented control: a short choice between two or three values, each with an optional count.
     v-model holds the value. -->
<script setup lang="ts">
import { inject } from 'vue'
import { PLACE, toValue } from './context'

defineProps<{
  opts: [value: string, label: string, count?: number][]
  label: string
  /* caption: a muted line of words above the control, what the choice is for */
  caption?: string | undefined
}>()
const value = defineModel<string>({ required: true })
/* in a filter bar the counts are bold and tabular; in the list tools of a page bar the control is a row of tabs */
const where = inject(PLACE, undefined)
</script>

<template>
  <span v-if="caption" class="ui-segcap">{{ caption }}</span>
  <div class="ui-seg" :class="toValue(where) && `ui-seg-in-${toValue(where)}`" role="group" :aria-label="label">
    <button v-for="[v, t, n] in opts" :key="v" type="button" :aria-pressed="v === value" @click="value = v">
      {{ n === undefined ? t : `${t} ` }}<b v-if="n !== undefined">{{ n }}</b>
    </button>
  </div>
</template>

<style>
.ui-segcap {
  display: block;
  margin-bottom: var(--ui-gap-s);
  color: var(--muted);
}

/* the segmented control: a pill of buttons, the chosen one filled with the accent */
.ui-seg {
  display: inline-flex;

  /* as wide as its choices, also as a line of its own in a page */
  align-self: flex-start;
  gap: 2px;
  padding: 2px;
  border-radius: var(--ui-r-row);
  background: var(--raise2);

  > button {
    height: var(--btn-hs);
    padding: 0 var(--btn-px);
    border-radius: var(--ui-r-row);
    color: var(--muted);
    font-size: 13px;
    font-weight: 500;

    &:hover {
      color: var(--text);
    }

    &[aria-pressed="true"] {
      background: var(--accent);
      color: var(--on-accent);
      font-weight: 700;
    }
  }

  &.ui-seg-in-fbar,
  &.ui-seg-in-fbar-compact {
    > button > b {
      margin-left: var(--ui-gap-s);
      font-weight: 600;
      font-variant-numeric: tabular-nums;
    }
  }

  /* the list tools of a page bar: a row of tabs, the chosen one underlined */
  &.ui-seg-in-pbar {
    gap: 2px;
    padding: 0;
    border: 0;
    background: none;

    > button {
      height: var(--h);
      padding: 0 12px;
      border-bottom: 2px solid transparent;
      border-radius: 0;
      background: none;
      color: var(--muted);

      &[aria-pressed="true"] {
        border-bottom-color: var(--accent);
        background: none;
        color: var(--text);
      }

      > b {
        margin-left: 6px;
      }
    }
  }
}
</style>
