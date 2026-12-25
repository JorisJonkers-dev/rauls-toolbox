<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- Setup, Instance: its name and its folder, or the instance that the settings name and that is not made yet. A Raul whose setup does not
     take a folder says what to write into its settings instead. -->
<script setup lang="ts">
import { computed, watch } from 'vue'
import { useOpened } from '../parts/opened'
import { useRead } from '../parts/reads'
import { draft, move, takesFolder } from '../parts/setup/setup'
import { useJobs } from '../service'
import { UiButton, UiChoice, UiField, UiNotice, UiPanel, UiStepNav, UiText } from '../ui'
import { useRequired } from './required'

const opened = useOpened()
const config = useRead('config_list', () => ({}))
const jobs = useJobs()
const free = computed(() => takesFolder(jobs.value))
/* the Instance of the settings, when nothing is made there yet */
const listed = computed(() => opened.profiles.length
  ? null
  : opened.instances.find((one) => one.current) ?? null)
const opts = computed((): [string, string, string][] => [
  ...(listed.value
    ? [
['listed', listed.value.name, listed.value.folder] satisfies [string, string, string],
      ]
    : []),
  ...(free.value
    ? [
['new', 'Another one', 'With a name and a folder that you choose.'] satisfies [string, string, string],
      ]
    : []),
])
watch(opts, ([first]) => {
  if (first && !opts.value.some(([id]) => id === draft.value.place)) {
    draft.value.place = first[0] === 'new'
      ? 'new'
      : 'listed'
  }
}, { immediate: true })
function pick(place: string): void {
  draft.value.place = place === 'new'
    ? 'new'
    : 'listed'
}
const taken = computed(() => {
  const name = draft.value.name.trim().toLowerCase()
  return opened.instances.some((one) => one.name.toLowerCase() === name)
})
const ready = computed(() => opts.value.length > 0
  && (draft.value.place === 'listed' || (!!draft.value.name.trim() && !taken.value && !!draft.value.folder.trim())))
const { blocked, press } = useRequired(() => ready.value)
</script>

<template>
  <UiPanel>
    <UiText spacing="block" text="An instance is a folder with your mods, their downloads and your profiles. Take a drive with room: the mods of a large list need tens of gigabytes." />
    <UiChoice v-if="opts.length > 1" :model-value="draft.place" :opts="opts" label="Which instance" @update:model-value="pick" />
    <UiNotice v-else-if="listed" kind="info" inline :text="`Raul makes the instance ${listed.name}`" :details="`In ${listed.folder}, as its settings say.`" />
    <UiNotice
      v-else-if="!free" kind="warn" inline text="This Raul has no place for an instance yet"
      :details="`Write it into the settings file ${config.value?.file ?? ''}: a line [storage], and under it root = &quot;the folder&quot;. Then look again.`"
    >
      <template #action><UiButton kind="sec" label="Look again" :busy="config.busy" @click="config.again()" /></template>
    </UiNotice>
    <template v-if="free && draft.place === 'new'">
      <UiField
        id="setupName" v-model="draft.name" label="Name" :max="80"
        :error="taken ? 'There is an instance with this name already' : blocked && !draft.name.trim() ? 'Required' : undefined"
      />
      <UiField
        id="setupFolder" v-model="draft.folder" label="Folder" mono hint="It is made when it is not there. A folder with something in it is refused."
        :error="blocked && !draft.folder.trim() ? 'Required' : undefined"
      />
    </template>
  </UiPanel>
  <UiStepNav :ready="ready" @back="move(-1)" @next="move(1)" @blocked="press" />
</template>
