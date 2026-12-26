<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- How far a group of features is: the four stages side by side, the most done on the left. The number stands next to it. -->
<script setup lang="ts">
import type { Counts } from '../data'
import { computed } from 'vue'
import { describe, MOST_DONE_FIRST, STAGE_WORDS } from '../words'

/* thin: the bar of a part or a group, next to the one of the whole */
const p = defineProps<{ counts: Counts; of: string; thin?: boolean | undefined }>()
const segments = computed(() => MOST_DONE_FIRST.filter((stage) => p.counts[stage] > 0).map((stage) => ({
  stage,
  title: `${STAGE_WORDS[stage]}: ${p.counts[stage]}`,
  grow: { flexGrow: p.counts[stage] },
})))
</script>

<template>
  <div class="s-bar" :class="{ 's-thin': thin }" role="img" :aria-label="describe(of, counts)">
    <i v-for="s in segments" :key="s.stage" :class="`s-is-${s.stage}`" :style="s.grow" :title="s.title" />
  </div>
</template>

<style>
.s-bar {
  display: flex;
  gap: 2px;
  height: 12px;
  overflow: hidden;
  border-radius: var(--ui-r-row);

  &.s-thin {
    height: 8px;
  }

  > i {
    flex: 1 1 0;
    min-width: 4px;
    background: var(--s-stage);
  }
}
</style>
