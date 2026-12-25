<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- How far a group of features is: the four stages side by side, the most done on the left. The number stands next to it. -->
<script setup lang="ts">
import type { Counts, Stage } from '../data'
import { computed } from 'vue'
import { nOfM, STAGE_WORDS, STAGES } from '../words'

const p = defineProps<{ counts: Counts; of: string }>()
const segments = computed(() => [...STAGES].reverse().filter((stage) => p.counts[stage] > 0).map((stage: Stage) => ({
  stage,
  title: `${STAGE_WORDS[stage]}: ${p.counts[stage]}`,
  grow: { flexGrow: p.counts[stage] },
})))
const words = computed(() => `${p.of}: ${nOfM(p.counts)} features are built`)
</script>

<template>
  <div class="s-bar" role="img" :aria-label="words">
    <i v-for="s in segments" :key="s.stage" :class="`s-is-${s.stage}`" :style="s.grow" :title="s.title" />
  </div>
</template>

<style>
.s-bar {
  display: flex;
  gap: 2px;
  height: 12px;
  overflow: hidden;
  border-radius: var(--ui-r-bar);
  background: var(--raise2);

  > i {
    flex: 1 1 0;
    min-width: 2px;
    background: var(--s-stage);
  }
}
</style>
