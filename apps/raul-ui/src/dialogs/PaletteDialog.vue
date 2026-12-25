<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The search of the top bar (Ctrl K): pages, what can be done from everywhere, profiles, commands, and the mods and plugins of the open
     profile. The arrow keys move through what is found and Enter takes it. It is there only while it
     is open, so nothing is asked for it before. A mod, a plugin and a command open the page that has them. -->
<script setup lang="ts">
import type { Found } from './palette'
import { computed, ref, watch } from 'vue'
import { useOfProfile, useOpened } from '../parts/opened'
import { openInstance, openProfile } from '../parts/profiles'
import { openSetup } from '../parts/setup/setup'
import { useJobs } from '../service'
import { navGroups } from '../shell'
import { UiPalette } from '../ui'
import { find, searching, showingKeys, want } from './palette'

const emit = defineEmits<{ page: [id: string] }>()
const opened = useOpened()
const jobs = useJobs()
const mods = useOfProfile(opened, 'mods_list', () => ({}))
const plugins = useOfProfile(opened, 'plugins_list', () => ({}))
const q = ref('')
const cur = ref(0)
/* opens the page that has it, with its name in the search of the page */
function show(page: string, name: string): () => void {
  return () => {
    emit('page', page)
    want(page, name)
  }
}
const all = computed((): Found[] => {
  const { instance } = opened
  return [
    ...navGroups().flatMap((group) => group.items).map((one) => ({
      icon: one.icon,
      label: one.label,
      kind: 'Page',
      run: () => emit('page', one.id),
    })),
    {
      icon: 'plus',
      label: 'Set up an instance',
      kind: 'Action',
      words: 'first setup new',
      run: openSetup,
    },
    {
      icon: 'info',
      label: 'Show the keys',
      kind: 'Action',
      words: 'keyboard shortcuts help',
      run: () => {
        showingKeys.value = true
      },
    },
    ...opened.profiles.filter((one) => !one.selected).map((one) => ({
      icon: 'user',
      label: one.name,
      kind: 'Profile',
      run: () => instance !== null && openProfile(instance, one.name),
    })),
    ...opened.instances.filter((one) => !one.current).map((one) => ({
      icon: 'folder',
      label: one.name,
      kind: 'Instance',
      run: () => openInstance(one.name),
    })),
    ...(mods.value?.mods ?? []).filter((one) => one.kind !== 'separator').map((one) => ({
      icon: 'mods',
      label: one.name,
      kind: 'Mod',
      run: show('mods', one.name),
    })),
    ...(plugins.value?.plugins ?? []).map((one) => ({
      icon: 'sliders',
      label: one.name,
      kind: 'Plugin',
      run: show('load', one.name),
    })),
    ...(jobs.value?.jobs ?? []).map((job) => ({
      icon: 'term',
      label: `raul ${job.path.join(' ')}`,
      kind: 'Command',
      words: job.summary,
      run: show('commands', job.name),
    })),
  ]
})
const items = computed(() => find(all.value, q.value))
watch(q, () => {
  cur.value = 0
})
function go(index: number): void {
  const one = items.value[index]
  if (!one) return
  searching.value = false
  one.run()
}
function move(by: number): void {
  const n = items.value.length
  if (n) cur.value = (cur.value + by + n) % n
}
</script>

<template>
  <UiPalette
    v-model="q" label="Search or go to" ph="Pages, profiles, mods, plugins, commands" :items="items" :cur="cur"
    @go="go" @move="move" @close="searching = false"
  />
</template>
