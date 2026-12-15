<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The gallery's overflow menu (⋮): the button opens UiMenu under it, right-aligned; a pick, Escape (focus goes back to
     the button) or a press outside closes it. Each pick emits pick with the item, and runs the item's run() when it has one. -->
<script setup lang="ts">
import type { MenuItem } from './types'
import { inject, ref } from 'vue'
import { PLACE, providePlace, toValue } from './context'
import UiButton from './UiButton.vue'
import UiMenu from './UiMenu.vue'

withDefaults(defineProps<{ items: MenuItem[]; title: string; icon?: string | undefined; k?: string | undefined; tour?: string | undefined }>(), { icon: 'more' })
const emit = defineEmits<{ pick: [item: MenuItem] }>()
/* the ⋮ is wrapped, so the page bar's "direct child" rule (it keeps its size) does not reach it; every other scope does */
const outer = inject(PLACE, undefined)
providePlace(() => toValue(outer) === 'pbar'
  ? undefined
  : toValue(outer))
const open = ref(false)
const root = ref<HTMLElement | null>(null)
function pick(it: MenuItem): void {
  open.value = false
  it.run?.()
  emit('pick', it)
}
function close(why: string): void {
  open.value = false
  if (why === 'escape') root.value?.querySelector('button')?.focus()
}
</script>

<template>
  <span ref="root" class="ui-more">
    <UiButton kind="ghost" :icon="icon" :k="k" :data-tour="tour" pop="menu" :exp="open" :title="title" @click="open = !open" />
    <UiMenu v-if="open" :label="title" :items="items" :anchor="root" @pick="pick" @close="close" />
  </span>
</template>

<style>
.ui-more {
  display: inline-flex;
}
</style>
