<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The gallery's Run button with its settings (runSplit, approved A): one accent button in two halves. The left half emits
     run; the caret opens the run's settings menu (items) in UiMenu, like UiMore. -->
<script setup lang="ts">
import type { MenuItem } from './types'
import { inject, ref } from 'vue'
import { PLACE, providePlace, toValue } from './context'
import UiButton from './UiButton.vue'
import UiMenu from './UiMenu.vue'

withDefaults(defineProps<{
  label?: string | undefined
  icon?: string | undefined
  items: MenuItem[]
  menuTitle?: string | undefined
  dis?: boolean | undefined
  busy?: boolean | undefined
  title?: string | undefined
}>(), { label: 'Run', icon: 'play', menuTitle: 'Settings of the run' })
const emit = defineEmits<{ run: []; pick: [item: MenuItem] }>()
/* in the page bar's first line the button keeps its width when the title is long */
const where = toValue(inject(PLACE, undefined))
providePlace('split')
const open = ref(false)
const root = ref<HTMLElement | null>(null)
function pick(it: MenuItem): void {
  open.value = false
  it.run?.()
  emit('pick', it)
}
function close(why: string): void {
  open.value = false
  if (why === 'escape') root.value?.querySelector<HTMLElement>('.ui-btn:last-child')?.focus()
}
</script>

<template>
  <span ref="root" class="ui-runsplit" :class="{ 'ui-runsplit-pbar': where === 'pbar' }">
    <UiButton kind="primary" :label="label" :icon="icon" :dis="dis" :busy="busy" :title="title" @click="emit('run')" />
    <UiButton kind="primary" icon="chevd" pop="menu" :exp="open" :title="menuTitle" :dis="busy" @click="open = !open" />
    <UiMenu v-if="open" :label="menuTitle" :items="items" :anchor="root" @pick="pick" @close="close" />
  </span>
</template>

<style>
.ui-runsplit {
  display: inline-flex;
  align-items: center;
  gap: 0;
  margin-left: auto;

  &.ui-runsplit-pbar {
    flex-shrink: 0;
  }
}
</style>
