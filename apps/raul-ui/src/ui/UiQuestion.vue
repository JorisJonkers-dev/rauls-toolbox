<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- Setup's step heading: one question per step, its icon, and at most one line under it. -->
<script setup lang="ts">
import UiIcon from './UiIcon.vue'

defineProps<{ icon: string; q: string; sub?: string | undefined }>()
</script>

<template>
  <div class="ui-q">
    <span class="ui-q-i"><UiIcon :name="icon" :size="22" /></span>
    <div><h2>{{ q }}</h2><p v-if="sub" class="ui-q-s">{{ sub }}</p></div>
  </div>
</template>

<style>
.ui-q {
  display: flex;
  align-items: center;
  gap: var(--ui-gap-l);
  margin: var(--ui-gap-s) 0 var(--ui-gap-l);

  h2 {
    display: flex;
    align-items: center;
    gap: var(--ui-gap-m);
    margin: 0;
    font-size: 1.25rem;
  }
}

.ui-q-i {
  display: inline-flex;
  flex: none;
  align-items: center;
  justify-content: center;
  width: 40px;
  height: 40px;
  border-radius: var(--ui-r-tile);
  background: var(--raise2);
  color: var(--accent);
}

.ui-q-s {
  margin: 2px 0 0;
  color: var(--muted);
  font-size: 0.9rem;
}
</style>
