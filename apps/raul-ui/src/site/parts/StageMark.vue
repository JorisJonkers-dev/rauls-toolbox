<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The words of a stage with its colour next to them. -->
<script setup lang="ts">
import type { Stage } from '../data'
import { STAGE_WORDS } from '../words'

defineProps<{ stage: Stage; words?: string | undefined }>()
</script>

<template>
  <span class="s-mark" :class="`s-is-${stage}`">{{ words ?? STAGE_WORDS[stage] }}</span>
</template>

<style>
.s-mark {
  display: inline-flex;
  gap: 8px;
  align-items: baseline;

  &::before {
    flex: none;
    width: 10px;
    height: 10px;
    border-radius: var(--ui-r-mark);
    background: var(--s-stage);
    content: "";
  }
}
</style>
