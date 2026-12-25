<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- One game option as a settings row: its label and the control its type asks for (a switch, a slider or a choice). The
     page holds the value; a change goes up as set (a slider or a choice) or toggle (a switch). dis shows it as it is. -->
<script setup lang="ts">
import { UiButton, UiSelect, UiSetRow, UiSlider, UiSwitch } from '../ui'

/* what the row needs to know of an option */
export interface GameField {
  id: string
  label: string
  type: 'select' | 'seg' | 'sw' | 'range' | 'sel'
  help?: string | undefined
  locked?: boolean | undefined
  pending?: boolean | undefined
  test?: boolean | undefined
  min?: number | undefined
  max?: number | undefined
  step?: number | undefined
  unit?: string | undefined
  names?: string[] | undefined
}
export interface GameOpt {
  f: GameField
  /* note: a muted word after the label (Not applied yet) */
  note?: string | undefined
  value: string | number | boolean
  opts: string[]
}
defineProps<{ row: GameOpt; dis?: boolean | undefined }>()
const emit = defineEmits<{ set: [id: string, value: string | number]; toggle: [id: string] }>()
const NOTE = 'Needs engine support'
</script>

<template>
  <UiSetRow
    :label="row.f.label" :help="row.f.help" :need="row.note ?? (row.f.pending ? NOTE : undefined)"
    :state="row.f.type === 'sw' ? (row.value ? 'On' : 'Off') : undefined"
  >
    <template v-if="row.f.test" #before>
      <UiButton kind="ghost" icon="play" title="Play a short tone" act="audTest" :dis="dis" />
    </template>
    <UiSwitch
      v-if="row.f.type === 'sw'" :model-value="!!row.value" :label="row.f.label" :dis="dis" :data-tour="`game-${row.f.id}`"
      @update:model-value="emit('toggle', row.f.id)"
    />
    <UiSlider
      v-else-if="row.f.type === 'range'" :model-value="Number(row.value)" :min="row.f.min ?? 0"
      :max="row.f.max ?? 100" :step="row.f.step" :label="row.f.label" :unit="row.f.unit" :names="row.f.names" :dis="dis"
      @update:model-value="emit('set', row.f.id, $event)"
    />
    <UiSelect
      v-else :model-value="String(row.value)" :opts="row.opts" :label="row.f.label" :dis="dis || row.f.locked" :tour="`game-${row.f.id}`"
      @update:model-value="emit('set', row.f.id, $event)"
    />
  </UiSetRow>
</template>
