<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The slider: a range with its value on the right (names: a word per value, unit: after the number). v-model. -->
<script setup lang="ts">
const p = withDefaults(defineProps<{
  min: number
  max: number
  step?: number | undefined
  label: string
  unit?: string | undefined
  names?: string[] | undefined
  dis?: boolean | undefined
}>(), { step: 1, unit: '' })
const v = defineModel<number>({ required: true })
const shown = (): string => p.names?.[v.value] ?? `${v.value}${p.unit}`
</script>

<template>
  <span class="ui-slider">
    <input
      v-model.number="v" type="range" class="ui-rng" :min="min" :max="max" :step="step" :aria-label="label" :disabled="dis"
    ><span class="ui-rv">{{ shown() }}</span>
  </span>
</template>

<style>
.ui-slider {
  display: inline-flex;
  align-items: center;
  gap: 10px;

  > .ui-rng {
    width: 220px;
    accent-color: var(--accent);
  }

  > .ui-rv {
    min-width: 64px;
    color: var(--text);
    font-variant-numeric: tabular-nums;
    font-weight: 400;
    text-align: right;
  }
}
</style>
