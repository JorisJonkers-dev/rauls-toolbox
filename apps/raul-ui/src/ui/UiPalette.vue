<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The search-or-go-to box (Ctrl K): a field and the rows that match, each an icon, a name and what it is (Page, Mod,
     Profile, Action). cur is the row that Enter takes: Enter and a click on a row emit go with its index, the arrow keys emit
     move (1 is down). A click beside the box and Escape emit close. The field has the focus as long as the box is open, and it goes back
     when it closes. v-model holds the text. -->
<script setup lang="ts">
import type { PaletteItem } from './types'
import { nextTick, onBeforeUnmount, onMounted, useTemplateRef, watch } from 'vue'
import UiIcon from './UiIcon.vue'
import UiSearch from './UiSearch.vue'

const p = defineProps<{ label: string; ph: string; items: PaletteItem[]; cur: number }>()
const emit = defineEmits<{ go: [index: number]; move: [by: 1 | -1]; close: [] }>()
const q = defineModel<string>({ default: '' })
const box = useTemplateRef<HTMLElement>('box')
const back = document.activeElement
onMounted(() => box.value?.querySelector('input')?.focus())
/* before a dialog that was opened from here asks where the focus was */
onBeforeUnmount(() => {
  if (back instanceof HTMLElement && back.isConnected) back.focus()
})
watch(() => p.cur, () => nextTick(() => {
  box.value?.querySelector('[aria-selected="true"]')?.scrollIntoView({ block: 'nearest' })
}))
</script>

<template>
  <div
    class="ui-pal-scrim" @click.self="emit('close')" @keydown.esc="emit('close')" @keydown.down.prevent="emit('move', 1)"
    @keydown.up.prevent="emit('move', -1)" @keydown.enter.prevent="emit('go', cur)" @keydown.tab.prevent
  >
    <div ref="box" class="ui-pal" role="dialog" aria-modal="true" :aria-label="label">
      <UiSearch v-model="q" :label="label" :ph="ph" wide />
      <div class="ui-pal-list" role="listbox">
        <button
          v-for="(it, i) in items" :key="`${it.kind} ${it.label}`" type="button" tabindex="-1" class="ui-pal-row" :class="{ 'ui-pal-on': i === cur }" role="option"
          :aria-selected="i === cur" @click="emit('go', i)"
        >
          <UiIcon :name="it.icon" :size="16" /><span>{{ it.label }}</span><span class="ui-pal-kind">{{ it.kind }}</span>
        </button>
        <div v-if="!items.length" class="ui-pal-none">Nothing found.</div>
      </div>
    </div>
  </div>
</template>

<style>
.ui-pal-scrim {
  position: fixed;
  inset: 0;
  z-index: 40;
  display: flex;
  align-items: flex-start;
  justify-content: center;
  padding-top: 12vh;
  background: color-mix(in srgb, var(--sunk) 70%, transparent);
}

.ui-pal {
  width: 600px;
  max-width: calc(100% - 32px);
  padding: 12px;
  border-radius: var(--ui-r-hero);
  background: var(--raise);
  box-shadow: var(--ui-shadow-float);
}

.ui-pal-row {
  display: flex;
  align-items: center;
  gap: var(--ui-gap-l);
  width: 100%;
  height: 42px;
  padding: 0 12px;
  border: 0;
  border-radius: var(--ui-r-card);
  background: none;
  color: inherit;
  font: inherit;
  text-align: left;
  cursor: pointer;

  &.ui-pal-on,
  &:focus-visible {
    background: var(--sel);
    outline: none;
  }
}

.ui-pal-kind {
  margin-left: auto;
  color: var(--muted);
  font-size: 0.84rem;
}

.ui-pal-none {
  padding: 10px 12px;
  color: var(--muted);
}
</style>
