<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- A switch with its words in front of it (Show disabled): the tool of a list that has two views. v-model is the switch. -->
<script setup lang="ts">
import UiSwitch from './UiSwitch.vue'

defineProps<{ label: string }>()
const on = defineModel<boolean | undefined>({ default: false })
</script>

<template>
  <label class="ui-toggle"><span>{{ label }}</span><UiSwitch v-model="on" :label="label" /></label>
</template>

<style>
.ui-toggle {
  display: inline-flex;
  gap: var(--ui-gap-m);
  align-items: center;
  cursor: pointer;
}
</style>
