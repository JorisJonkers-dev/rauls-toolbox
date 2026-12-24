<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The options of a job, drawn from its description only: a switch, a choice, or a text field, and for a list one row per value
     with an empty one at the end. What is wrong stands at the row of the value. It works for a job that this build has never heard
     of. The page holds the values. -->
<script setup lang="ts">
import type { FormValues, JobSpec, ParamSpec, Wrong } from '../service'
import { labelOf, plainText, shownTexts, wordsOf } from '../service'
import { UiEmpty, UiField, UiSelect, UiSetRow, UiSettings, UiSwitch } from '../ui'

defineProps<{ spec: JobSpec; wrong: Wrong; dis?: boolean | undefined }>()
const values = defineModel<FormValues>({ required: true })
const NONE = 'Not set'

function set(p: ParamSpec, value: string[] | boolean): void {
  values.value = { ...values.value, [p.name]: value }
}
function setText(p: ParamSpec, at: number, text: string): void {
  set(p, shownTexts(p, values.value[p.name]).map((old, i) => i === at
    ? text
    : old))
}
/* the words of a choice as they are drawn */
const drawn = (p: ParamSpec): string[] | undefined => wordsOf(p)?.map((word) => word || NONE)
function hint(p: ParamSpec): string {
  const help = plainText(p.help)
  return p.required
    ? `${help} Required.`
    : help
}
/* a list gives each value a row of its own: Keep, Keep 2, Keep 3 */
function nameOf(p: ParamSpec, i: number): string {
  return i
    ? `${labelOf(p)} ${i + 1}`
    : labelOf(p)
}
</script>

<template>
  <UiEmpty v-if="!spec.params.length" text="This command has no options" />
  <UiSettings v-else>
    <template v-for="p in spec.params" :key="p.name">
      <UiSetRow v-if="p.kind === 'switch'" :label="labelOf(p)" :help="hint(p)">
        <UiSwitch
          :model-value="values[p.name] === true" :label="labelOf(p)" :dis="dis"
          @update:model-value="set(p, $event === true)"
        />
      </UiSetRow>
      <template v-else>
        <UiSetRow
          v-for="(text, i) in shownTexts(p, values[p.name])" :key="i" :label="nameOf(p, i)"
          :for-id="drawn(p) ? undefined : `job-${p.name}-${i}`" :help="i ? undefined : hint(p)" :err="wrong[p.name]?.[i]"
        >
          <UiSelect
            v-if="drawn(p)" :opts="drawn(p) ?? []" :label="nameOf(p, i)" :dis="dis" :model-value="text || NONE"
            @update:model-value="setText(p, i, $event === NONE ? '' : $event)"
          />
          <UiField
            v-else :id="`job-${p.name}-${i}`" compact :label="nameOf(p, i)" :mono="p.kind === 'path'" :model-value="text"
            :dis="dis" @update:model-value="setText(p, i, $event ?? '')"
          />
        </UiSetRow>
      </template>
    </template>
  </UiSettings>
</template>
