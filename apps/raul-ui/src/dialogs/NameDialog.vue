<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- A name to type: a new profile or group, a rename, a copy. Enter does what the main button does. Whether the name can be used is
     for the job to say. -->
<script setup lang="ts">
import { ref } from 'vue'
import { UiButton, UiDialog, UiField, UiText } from '../ui'

const p = defineProps<{ title: string; name?: string | undefined; ok: string; hint?: string | undefined }>()
const emit = defineEmits<{ name: [name: string]; close: [] }>()
const typed = ref(p.name ?? '')
function done(): void {
  const name = typed.value.trim()
  if (name) emit('name', name)
}
</script>

<template>
  <UiDialog :title="title" @close="emit('close')">
    <UiField id="nameIn" v-model="typed" label="Name" :max="80" @enter="done" />
    <UiText v-if="hint" spacing="block" :text="hint" />
    <template #actions>
      <UiButton kind="ghost" label="Cancel" @click="emit('close')" />
      <UiButton kind="primary" :label="ok" :dis="!typed.trim()" data-tour="name-ok" @click="done" />
    </template>
  </UiDialog>
</template>
