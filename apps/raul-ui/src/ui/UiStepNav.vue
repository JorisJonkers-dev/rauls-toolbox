<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The footer of a Setup step: Back, then Skip (only when skip is set, for optional steps), then Next. It owns the order;
     the step decides what each one does. Next is the shared one: never disabled, red and shaking when pressed early (blocked).
     Two variants for a step that works differently: hold is a plain Next that is greyed out until the step lets it go
     (hold true, with holdTitle as its title), and alt swaps Next for one secondary action (alt is its label). -->
<script setup lang="ts">
import UiButton from './UiButton.vue'
import UiNextButton from './UiNextButton.vue'
import UiWizNav from './UiWizNav.vue'

withDefaults(defineProps<{
  ready: boolean
  label?: string | undefined
  busy?: boolean | undefined
  skip?: boolean | undefined
  back?: boolean | undefined
  hold?: boolean | undefined
  holdTitle?: string | undefined
  alt?: string | undefined
}>(), {
  back: true,
  /* a switch that is not given counts as off; this one must be told from off */
  hold: undefined,
})
const emit = defineEmits<{ back: []; skip: []; next: []; blocked: []; alt: [] }>()
</script>

<template>
  <UiWizNav>
    <template v-if="back" #back><UiButton kind="ghost" icon="back" label="Back" @click="emit('back')" /></template>
    <UiButton v-if="skip" kind="ghost" label="Skip" @click="emit('skip')" />
    <UiButton v-if="alt" kind="sec" icon="plus" :label="alt" @click="emit('alt')" />
    <UiButton
      v-else-if="hold !== undefined" kind="primary" :label="label ?? 'Next'" trail="chev" :dis="hold"
      :title="hold ? holdTitle : undefined" data-test="setup-next" @click="emit('next')"
    />
    <UiNextButton v-else :ready="ready" :label="label" :busy="busy" data-test="setup-next" @next="emit('next')" @blocked="emit('blocked')" />
  </UiWizNav>
</template>
