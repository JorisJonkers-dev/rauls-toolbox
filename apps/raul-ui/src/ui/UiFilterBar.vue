<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The gallery's filter bar: search, filter chips, drop-down filters and the count, in that order. It never sorts: sorting
     lives on the column header row (UiColumns). v-model is the list's state (newList() in list.ts). -->
<script setup lang="ts">
import type { ListState } from './types'
import { computed } from 'vue'
import { providePlace } from './context'
import UiChip from './UiChip.vue'
import UiSearch from './UiSearch.vue'
import UiSeg from './UiSeg.vue'
import UiSelect from './UiSelect.vue'

const p = withDefaults(defineProps<{
  ph?: string | undefined
  label?: string | undefined
  chips?: [value: string, label: string, count?: number][] | undefined
  sels?: [id: string, label: string, opts: [value: string, label: string][]][] | undefined
  count?: [shown: number, total: number] | undefined
  noun?: string | undefined
  search?: boolean | undefined
  compact?: boolean | undefined
}>(), {
  ph: 'Search',
  label: 'Search',
  noun: 'result',
  search: true,
})
/* the search, the chips and the drop-downs size themselves for this bar */
providePlace(computed(() => (p.compact ? 'fbar-compact' : 'fbar')))
const s = defineModel<ListState>({ required: true })
const selLabel = (opts: [string, string][], id: string): string => (opts.find((o) => o[0] === s.value.x[id]) ?? opts[0])?.[1] ?? ''
function setSel(opts: [string, string][], id: string, label: string): void {
  const o = opts.find((x) => x[1] === label)
  if (o) {
    s.value = {
      ...s.value,
      x: { ...s.value.x, [id]: o[0] },
    }
  }
}
</script>

<template>
  <div class="ui-fbar" :class="{ 'ui-fbar-compact': compact }">
    <UiSearch v-if="search" :model-value="s.q" :label="label" :ph="ph" @update:model-value="s = { ...s, q: $event ?? '' }" />
    <UiSeg v-if="chips" :model-value="s.f" :opts="chips" label="Filter" @update:model-value="s = { ...s, f: $event }" />
    <UiSelect
      v-for="[id, l, opts] in sels" :key="id" :model-value="selLabel(opts, id)" :opts="opts.map((o) => o[1])" :label="l"
      @update:model-value="setSel(opts, id, $event)"
    />
    <UiChip
      v-if="count" class="ui-fbn" role="status"
      :n="count[0] === count[1] ? `${count[1]} ${noun}${count[1] === 1 ? '' : 's'}` : `${count[0]} of ${count[1]}`"
    />
  </div>
</template>

<style>
.ui-fbar {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: var(--ui-gap-l);
  margin: 0 0 14px;

  &.ui-fbar-compact {
    flex-wrap: nowrap;
  }
}

/* how many the list shows, at the right end */
.ui-fbn {
  margin-left: auto;
  font-variant-numeric: tabular-nums;
  white-space: nowrap;

  .ui-fbar-compact > & {
    margin-left: 0;
  }
}
</style>
