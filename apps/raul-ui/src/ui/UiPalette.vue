<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The search-or-go-to box (Ctrl K): a field and the rows that match, each an icon, a name and what it is (Page, Mod,
     Profile, Action). cur is the row Enter takes; the owner moves it with the arrow keys and takes it on Enter. A click on
     a row emits go with its index, a click beside the box or Escape emits close. v-model holds the text. -->
<script setup lang="ts">
import type { PaletteItem } from './types'
import UiIcon from './UiIcon.vue'
import UiSearch from './UiSearch.vue'

defineProps<{ label: string; ph: string; items: PaletteItem[]; cur: number; k?: string | undefined }>()
const emit = defineEmits<{ go: [index: number]; close: [] }>()
const q = defineModel<string>({ default: '' })
</script>

<template>
  <div class="ui-pal-scrim" @click.self="emit('close')" @keydown.esc="emit('close')">
    <div class="ui-pal" role="dialog" aria-modal="true" :aria-label="label">
      <UiSearch v-model="q" :label="label" :ph="ph" :k="k" wide />
      <div class="ui-pal-list" role="listbox">
        <button
          v-for="(it, i) in items" :key="it.label" type="button" class="ui-pal-row" :class="{ 'ui-pal-on': i === cur }" role="option"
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
