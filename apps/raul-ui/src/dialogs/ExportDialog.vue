<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- Writes the open profile as a mod list that others can install: the names, the order and where each mod came from. No file of a mod is
     in it. The mods whose origin nobody knows are named afterwards. -->
<script setup lang="ts">
import type { Of } from '../parts/opened'
import type { OutcomeOf } from '../service'
import { computed, ref, shallowRef } from 'vue'
import { changes } from '../parts/change'
import { plainText } from '../service'
import { UiButton, UiDialog, UiField, UiLines, UiSelect, UiSetRow, UiSettings, UiText } from '../ui'

const p = defineProps<{ of: Of; lists: OutcomeOf<'modlist_list'>['lists'] }>()
const emit = defineEmits<{ close: [] }>()
const NONE = 'No list'
const name = ref(p.of.profile)
const file = ref('')
const from = ref(NONE)
const lists = computed(() => p.lists.filter((one) => !one.problem))
const written = shallowRef<OutcomeOf<'modlist_export'> | null>(null)
function write(): void {
  const notes = lists.value.find((one) => (one.name ?? one.id) === from.value)?.id
  void changes.ask({
    job: 'modlist_export',
    request: {
      ...p.of,
      name: name.value.trim(),
      output: file.value.trim(),
      ...(notes && { notes }),
    },
    title: 'Write the list?',
    ok: 'Write it',
    done: (outcome) => {
      written.value = outcome
    },
  })
}
</script>

<template>
  <UiDialog v-if="written" title="The list is written" size="wide" @close="emit('close')">
    <UiText spacing="block" :text="`${written.written ?? ''}: ${written.mods} mods, in their order.`" />
    <template v-if="written.by_hand.length">
      <UiText spacing="block" text="Nobody knows where these came from. Who installs the list has to find them:" />
      <UiLines :lines="written.by_hand" label="Mods without an origin" />
    </template>
    <template v-if="written.damaged.length">
      <UiText spacing="block" text="The answers that these were installed with cannot be read, so the list has none for them:" />
      <UiLines :lines="written.damaged.map(plainText)" label="Mods without their answers" />
    </template>
    <template #actions><UiButton kind="primary" label="Close" @click="emit('close')" /></template>
  </UiDialog>
  <UiDialog v-else :title="`Export ${of.profile}`" size="wide" @close="emit('close')">
    <UiText spacing="block" text="The list has the names of the mods, their order and where each came from. No file of a mod or of the game is in it." />
    <UiField id="exportName" v-model="name" label="Name of the list" :max="80" />
    <UiField id="exportFile" v-model="file" label="File to write, with its folder" hint="For example my-mods.toml in your home folder." @enter="file.trim() && name.trim() && write()" />
    <UiSettings>
      <UiSetRow label="Made from a list" help="Then the new one keeps what that list says about the choices of installers.">
        <UiSelect v-model="from" label="Made from a list" :opts="[NONE, ...lists.map((one) => one.name ?? one.id)]" />
      </UiSetRow>
    </UiSettings>
    <template #actions>
      <UiButton kind="ghost" label="Cancel" @click="emit('close')" />
      <UiButton kind="primary" label="Continue" :dis="!file.trim() || !name.trim()" @click="write" />
    </template>
  </UiDialog>
</template>
