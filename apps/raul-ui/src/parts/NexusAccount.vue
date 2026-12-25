<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The Nexus Mods account as one tall row. The key is checked only when the player asks, because that asks Nexus Mods. A key is never
     typed into this window: the command line saves it. -->
<script setup lang="ts">
import type { MenuItem, RowParts } from '../ui'
import { computed } from 'vue'
import { isBusy, useRun } from '../service'
import { UiAvatar, UiButton, UiMore, UiRow, UiStatus, UiTag } from '../ui'
import { changes } from './change'
import { endOf } from './jobRun'

const PARTS: RowParts = {
  lead: '40px',
  tags: 'max-content',
  acts: 'max-content',
  menu: true,
}
const PLACES = { environment: 'the environment', keyring: 'the keyring', file: 'a file' }
const check = useRun('account_nexus_key_status')
const busy = computed(() => isBusy(check.value.phase))
const known = computed(() => check.value.value)
const account = computed(() => known.value?.account ?? null)
const line = computed(() => {
  const end = endOf(check.value)
  if (end?.kind === 'err') return end.text
  if (!known.value) return 'Check your key to see your account.'
  if (!known.value.place) return 'There is no key. Save yours with raul account nexus-key set in a terminal.'
  const place = `The key is in ${PLACES[known.value.place]}.`
  if (!known.value.accepted) return `Nexus Mods does not take this key. ${place}`
  return `${account.value?.premium
    ? 'Every Nexus mod downloads by itself.'
    : 'You open each mod page yourself.'} ${place}`
})
const items = computed((): MenuItem[] => [
  {
    label: 'Remove key…',
    icon: 'trash',
    danger: true,
    run: () => void changes.ask({
      job: 'account_nexus_key_clear',
      request: {},
      title: 'Remove the key of Nexus Mods?',
      ok: 'Remove',
      danger: true,
      done: () => void check.start({}),
    }),
  },
])
</script>

<template>
  <UiRow :parts="PARTS" tall :sub="line">
    <template #lead><UiAvatar :name="account?.name" icon="key" /></template>
    <template #name>{{ account?.name ?? 'Nexus Mods' }}</template>
    <template #tags>
      <UiStatus v-if="busy" kind="run" label="Checking…" />
      <UiTag v-else-if="account" :label="account.premium ? 'Premium' : 'Free'" :tone="account.premium ? 'ok' : 'info'" />
    </template>
    <template #acts><UiButton sm icon="refresh" label="Check the key" :dis="busy" @click="check.start({})" /></template>
    <template #menu><UiMore :items="items" title="More: remove the key" /></template>
  </UiRow>
</template>
