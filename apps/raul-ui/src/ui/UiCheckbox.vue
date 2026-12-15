<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The one checkbox. v-model: true | false | 'mixed'; a click on mixed ticks it. -->
<script setup lang="ts">
import UiIcon from './UiIcon.vue'

defineProps<{ label: string; dis?: boolean | undefined }>()
const on = defineModel<boolean | 'mixed' | undefined>({ default: false })
</script>

<template>
  <button
    type="button" class="ui-check" :class="{ 'ui-check-mixed': on === 'mixed' }" role="checkbox" :aria-checked="on === 'mixed' ? 'mixed' : on"
    :aria-label="label" :disabled="dis" @click="on = on !== true"
  >
    <span v-if="on === 'mixed'" class="ui-check-dash" /><UiIcon v-else-if="on" name="check" :size="15" />
  </button>
</template>

<style>
.ui-check {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 22px;
  height: 22px;
  border-radius: var(--ui-r-check);
  border: 1.5px solid var(--ctl);
  flex: none;
  color: var(--on-accent);

  &[aria-checked="true"],
  &.ui-check-mixed {
    background: var(--accent);
    border-color: var(--accent);
  }
}

.ui-check-dash {
  display: block;
  width: 10px;
  height: 2px;
  background: var(--on-accent);
  margin: auto;
  border-radius: var(--ui-r-dash);
}
</style>
