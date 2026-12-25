<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- A name to type: a new profile or group, a rename, a copy; with label also an address or a file. Enter does what the main button does.
     Whether it can be used is for the job to say. -->
<script setup lang="ts">
import { ref } from 'vue'
import FolderButton from '../parts/FolderButton.vue'
import { UiButton, UiDialog, UiField, UiText } from '../ui'

const p = defineProps<{
  title: string
  name?: string | undefined
  ok: string
  hint?: string | undefined
  label?: string | undefined
  /* what is typed is a folder, so it can be chosen too */
  folder?: boolean | undefined
}>()
const emit = defineEmits<{ name: [name: string]; close: [] }>()
const typed = ref(p.name ?? '')
function done(): void {
  const name = typed.value.trim()
  if (name) emit('name', name)
}
</script>

<template>
  <UiDialog :title="title" @close="emit('close')">
    <UiField id="nameIn" v-model="typed" :label="label ?? 'Name'" :max="label ? undefined : 80" @enter="done">
      <template v-if="folder" #trail><FolderButton @pick="typed = $event" /></template>
    </UiField>
    <UiText v-if="hint" spacing="block" :text="hint" />
    <template #actions>
      <UiButton kind="ghost" label="Cancel" @click="emit('close')" />
      <UiButton kind="primary" :label="ok" :dis="!typed.trim()" @click="done" />
    </template>
  </UiDialog>
</template>
