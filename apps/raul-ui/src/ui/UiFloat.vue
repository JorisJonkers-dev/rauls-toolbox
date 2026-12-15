<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- A small panel that floats over the window, bottom right, without a scrim: a title with a close button, a body (#default)
     and a row of buttons (#actions). It does not hold the focus; the page under it stays in use. Emits close. -->
<script setup lang="ts">
import UiButton from './UiButton.vue'

withDefaults(defineProps<{ title: string; closeTitle?: string | undefined }>(), { closeTitle: 'Close' })
const emit = defineEmits<{ close: [] }>()
</script>

<template>
  <div class="ui-flbox" role="dialog" :aria-label="title">
    <div class="ui-flbox-h">
      <b>{{ title }}</b>
      <UiButton kind="ghost" icon="x" :title="closeTitle" @click="emit('close')" />
    </div>
    <slot />
    <div v-if="$slots.actions" class="ui-flbox-a"><slot name="actions" /></div>
  </div>
</template>

<style>
.ui-flbox {
  position: fixed;
  right: var(--ui-gap-l);
  bottom: 44px;
  z-index: 58;
  width: 340px;
  max-height: 640px;
  overflow: auto;
  box-sizing: border-box;
  padding: var(--ui-gap-l) var(--ui-pad-card);
  border-radius: var(--ui-r-hero);
  background: var(--raise2);
  box-shadow: var(--ui-shadow-float);
}

.ui-flbox-h {
  display: flex;
  align-items: center;
  justify-content: space-between;
  margin-bottom: var(--ui-gap-m);
}

.ui-flbox-a {
  display: flex;
  justify-content: flex-end;
  gap: var(--ui-gap-m);
  margin-top: var(--ui-gap-m);
}
</style>
