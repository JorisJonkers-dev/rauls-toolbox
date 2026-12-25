<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- Setup, Instance: its name and its folder, or the instance that the settings name and that is not made yet. Raul offers a name and a
     folder that fit the copy of the game; the folder follows the name until the player types one. -->
<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import FolderButton from '../parts/FolderButton.vue'
import { useOpened } from '../parts/opened'
import { useRead } from '../parts/reads'
import { draft, move } from '../parts/setup/setup'
import { sizeOf } from '../parts/words'
import { UiChoice, UiField, UiNotice, UiPanel, UiStepNav, UiText } from '../ui'
import { useRequired } from './required'

const opened = useOpened()
/* the Instance of the settings, when nothing is made there yet */
const listed = computed(() => opened.profiles.length
  ? null
  : opened.instances.find((one) => one.current) ?? null)
watch(listed, (one) => {
  if (!one) draft.value.place = 'new'
}, { immediate: true })
const opts = computed((): [string, string, string][] => listed.value
  ? [
      ['listed', listed.value.name, listed.value.folder],
      ['new', 'Another one', 'With a name and a folder that you choose.'],
    ]
  : [])
function pick(place: string): void {
  draft.value.place = place === 'new'
    ? 'new'
    : 'listed'
}
/* the name as it was when the field was left */
const named = ref(draft.value.name.trim())
const taken = computed(() => {
  const name = draft.value.name.trim().toLowerCase()
  return opened.instances.some((one) => one.name.toLowerCase() === name)
})
const offer = useRead('game_space', () => draft.value.place === 'new' && draft.value.game
  ? {
      game: draft.value.game,
      ...(named.value && { instance: named.value }),
    }
  : null)
watch(() => offer.value, (found) => {
  if (!found) return
  const { folder } = found.folder
  draft.value.name ||= found.instance
  if (!draft.value.folder || draft.value.folder === draft.value.offered) draft.value.folder = folder
  draft.value.offered = folder
}, { immediate: true })
const hint = computed(() => {
  const found = offer.value
  if (!found || draft.value.folder !== found.folder.folder) return offer.error || 'Raul makes it. A folder that is there already is refused.'
  const { free_bytes: free } = found.folder
  return [
    found.offered === 'next-to-the-game'
      ? 'Next to the game, so its files need no room twice.'
      : 'In Raul’s own folder: next to the game there is no place on the same drive.',
    ...(typeof free === 'number'
      ? [`${sizeOf(free)} free.`]
      : []),
  ].join(' ')
})
/* a part of a path says something only in a terminal, which is in a folder itself */
const whole = computed(() => /^(?:\/|\\\\|[a-z]:[\\/])/i.test(draft.value.folder.trim()))
const problem = computed(() => {
  if (!draft.value.folder.trim()) return 'Required'
  return whole.value
    ? undefined
    : 'Type the whole path, from the drive on'
})
const ready = computed(() => draft.value.place === 'listed' || (!!draft.value.name.trim() && !taken.value && whole.value))
const { blocked, press } = useRequired(() => ready.value)
/* A folder that follows the name has to be that of the name as it is now, so Next waits for it. When Raul refuses the name, the reason
   is under the folder and the page stays. */
const follows = computed(() => draft.value.place === 'new' && draft.value.folder === draft.value.offered)
const waits = ref(false)
function next(): void {
  named.value = draft.value.name.trim()
  if (follows.value) waits.value = true
  else move(1)
}
watch(() => waits.value && (!!offer.value || !!offer.error), (known) => {
  if (!known) return
  waits.value = false
  if (offer.value) move(1)
})
</script>

<template>
  <UiPanel>
    <UiText spacing="block" text="An instance is a folder with your mods, their downloads and your profiles. Take a drive with room: the mods of a large list need tens of gigabytes." />
    <UiChoice v-if="opts.length" :model-value="draft.place" :opts="opts" label="Which instance" @update:model-value="pick" />
    <UiNotice v-if="listed && draft.place === 'listed'" kind="info" inline :text="`Raul makes the instance ${listed.name}`" :details="`In ${listed.folder}, as its settings say.`" />
    <template v-else>
      <UiField
        id="setupName" v-model="draft.name" label="Name" :max="80"
        :error="taken ? 'There is an instance with this name already' : blocked && !draft.name.trim() ? 'Required' : undefined" @blur="named = draft.name.trim()"
      />
      <UiField id="setupFolder" v-model="draft.folder" label="Folder" mono :hint="hint" :error="blocked ? problem : undefined">
        <template #trail><FolderButton @pick="draft.folder = $event" /></template>
      </UiField>
    </template>
  </UiPanel>
  <UiStepNav :ready="ready" @back="move(-1)" @next="next" @blocked="press" />
</template>
