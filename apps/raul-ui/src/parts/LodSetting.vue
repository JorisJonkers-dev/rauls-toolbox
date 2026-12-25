<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- One LOD setting with what it does: a switch, or a field for a number or a list. A change goes to the page, which asks for it; the field
     shows what is set until then. -->
<script setup lang="ts">
import type { OutcomeOf } from '../service'
import { computed, ref, watch } from 'vue'
import { UiButton, UiField, UiSetRow, UiSwitch, UiTag } from '../ui'
import { SETTINGS } from './lodWords'

export type LodOption = OutcomeOf<'lod_settings_show'>['options'][number]
const p = defineProps<{ option: LodOption; warning?: string | undefined }>()
/* set: the words of the new value; without any a list is empty and a number takes its default again */
const emit = defineEmits<{ set: [words: string[]]; unset: [] }>()
const words = computed((): [label: string, help: string] => SETTINGS[p.option.key] ?? [p.option.key, ''])
const list = computed(() => ['names', 'records', 'scales'].includes(p.option.kind))
function textOf(value: unknown): string {
  if (value === null || value === undefined) return ''
  if (Array.isArray(value)) return value.map(String).join(', ')
  return typeof value === 'object'
    ? Object.entries(value).map(([id, n]) => `${id}=${String(n)}`).join(', ')
    : String(value)
}
const now = computed(() => textOf(p.option.value))
const typed = ref(now.value)
watch(() => p.option, () => {
  typed.value = now.value
})
const range = computed(() => p.option.min === null || p.option.min === undefined
  ? ''
  : p.option.max === null || p.option.max === undefined || p.option.max > 1e6
    ? ` At least ${p.option.min}.`
    : ` From ${p.option.min} to ${p.option.max}.`)
function done(): void {
  const next = list.value
    ? typed.value.split(',').map((one) => one.trim()).filter(Boolean)
    : [
        typed.value.trim(),
      ].filter(Boolean)
  if (next.join(', ') === now.value) return
  if (next.length || list.value) emit('set', next)
  else emit('unset')
}
</script>

<template>
  <UiSetRow :label="words[0]" :help="`${words[1]}${range}`" :err="warning" :for-id="option.kind === 'switch' ? undefined : `lod-${option.key}`">
    <template v-if="option.overridden" #before>
      <UiTag label="Changed" tone="info" />
      <UiButton kind="ghost" sm icon="undo" :title="`Back to the default: ${textOf(option.default) || 'empty'}`" @click="emit('unset')" />
    </template>
    <UiSwitch v-if="option.kind === 'switch'" :model-value="option.value === true" :label="words[0]" @update:model-value="emit('set', [String(option.value !== true)])" />
    <UiField
      v-else :id="`lod-${option.key}`" v-model="typed" compact mono :label="words[0]" @enter="done"
    >
      <template #trail>
        <UiButton v-if="typed.trim() !== now" kind="ghost" sm icon="check" title="Use this value" @click="done" />
      </template>
    </UiField>
  </UiSetRow>
</template>
