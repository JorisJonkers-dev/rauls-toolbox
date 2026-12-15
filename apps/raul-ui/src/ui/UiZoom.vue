<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- A picture shown full size over the dialog behind it, with its caption; a click anywhere, or Escape (the app's), closes
     it. The same picture as UiPicture; zoom here means the whole window, not the pan of Side by side. -->
<script setup lang="ts">
import type { SceneOpts } from './art'
import { onBeforeUnmount, onMounted } from 'vue'
import UiPicture from './UiPicture.vue'

defineProps<SceneOpts>()
const emit = defineEmits<{ close: [] }>()
/* Escape closes the picture only, not the dialog under it: the window sees the key before the dialog does */
function key(ev: KeyboardEvent): void {
  if (ev.key !== 'Escape') return
  ev.stopPropagation()
  emit('close')
}
onMounted(() => window.addEventListener('keydown', key, true))
onBeforeUnmount(() => window.removeEventListener('keydown', key, true))
</script>

<template>
  <div class="ui-zoomscrim" @click="emit('close')">
    <button
      type="button" class="ui-zoom" data-k="zoom" :aria-label="`${label}. Close the full size picture`"
      @click.stop="emit('close')"
    >
      <UiPicture v-bind="$props" :caption="label" />
    </button>
  </div>
</template>

<style>
.ui-zoomscrim {
  position: fixed;
  inset: 0;
  z-index: 50;
  display: flex;
  align-items: center;
  justify-content: center;
  background: color-mix(in srgb, var(--sunk) 82%, transparent);
}

.ui-zoom {
  display: block;
  width: min(1100px, calc(100vw - 48px));
  max-height: calc(100vh - 48px);
  padding: var(--ui-gap-l);
  border-radius: var(--ui-r-card);
  overflow: hidden;
  background: var(--raise);
  box-shadow: var(--ui-shadow-float);
  cursor: zoom-out;
  text-align: left;
}
</style>
