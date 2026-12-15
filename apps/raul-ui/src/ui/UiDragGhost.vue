<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- What follows the pointer while a row is dragged: the handle, the name and a tag (Moving). x and y are where the
     pointer is, in the window's own pixels. -->
<script setup lang="ts">
import UiIcon from './UiIcon.vue'
import UiTag from './UiTag.vue'

defineProps<{ x: number; y: number; label: string; tag: string; mono?: boolean | undefined }>()
</script>

<template>
  <div class="ui-dghost" :style="{ left: `${x + 12}px`, top: `${y - 18}px` }">
    <UiIcon name="grip" :size="16" /><b :class="{ 'ui-dghost-mono': mono }">{{ label }}</b><UiTag :label="tag" tone="acc" />
  </div>
</template>

<style>
.ui-dghost {
  position: fixed;
  z-index: 60;
  display: flex;
  align-items: center;
  gap: var(--ui-gap-l);
  width: 520px;
  padding: 10px var(--ui-pad-card);
  border-radius: var(--ui-r-tile);
  background: var(--sel);
  box-shadow: var(--ui-shadow-drag);
  pointer-events: none;
  transform: rotate(-1.2deg);
}

.ui-dghost-mono {
  cursor: text;
  user-select: text;
  font-family: var(--mono);
  font-size: 0.9em;
}
</style>
