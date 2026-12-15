<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- One thing of a collection's overview as a card: its icon, a bold line with a muted line under it, and its one button
     (#default) at the end. Put several in UiTaskCards. -->
<script setup lang="ts">
import { providePlace } from './context'
import UiIcon from './UiIcon.vue'

defineProps<{ icon: string; title: string; sub: string }>()

providePlace('task')
</script>

<template>
  <div class="ui-task">
    <span class="ui-task-i"><UiIcon :name="icon" :size="18" /></span>
    <div class="ui-task-t">
      <b>{{ title }}</b><span class="ui-task-s">{{ sub }}</span>
    </div>
    <slot />
  </div>
</template>

<style>
.ui-task {
  display: flex;
  gap: var(--ui-gap-l);
  align-items: center;
  margin: 0;
  padding: var(--ui-gap-l) var(--ui-pad-card);
  border-radius: var(--ui-r-row);
  background: var(--raise);

  [data-hc="1"] & {
    border: 1px solid var(--line);
  }
}

.ui-task-i {
  display: inline-flex;
  color: var(--muted);
}

.ui-task-s {
  color: var(--muted);
}

.ui-task-t {
  display: flex;
  flex: 1;
  flex-direction: column;
  min-width: 0;
}
</style>
