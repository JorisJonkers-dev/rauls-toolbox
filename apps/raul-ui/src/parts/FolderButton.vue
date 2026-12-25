<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The button in a field for a folder: it opens the dialog of the system, and gives the folder that the player chose there. A folder
     can always be typed too, so where nobody can open the dialog there is no button. -->
<script setup lang="ts">
import { ref } from 'vue'
import { useChooseFolder } from '../service'
import { UiButton } from '../ui'
import { tell } from './toasts'

defineProps<{ dis?: boolean | undefined }>()
const emit = defineEmits<{ pick: [folder: string] }>()
const choose = useChooseFolder()
const isOpen = ref(false)
async function open(): Promise<void> {
  if (!choose || isOpen.value) return
  isOpen.value = true
  try {
    const folder = await choose()
    if (folder !== null) emit('pick', folder)
  } catch (error) {
    const why = error instanceof Error
      ? error.message
      : String(error)
    tell({ text: `The folder could not be chosen: ${why}. You can type it in the field.`, undo: false, bad: true })
  } finally {
    isOpen.value = false
  }
}
</script>

<template>
  <UiButton v-if="choose" kind="ghost" sm icon="folder" title="Choose the folder" :busy="isOpen" :dis="dis" @click="open" />
</template>
