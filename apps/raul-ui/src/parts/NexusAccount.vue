<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The Nexus Mods account as one tall row, and under it the field for the key where there is a Raul to save it. The key is checked only
     when the player asks, because that asks Nexus Mods. A key that is typed is handed over once: the field is empty before the call, so
     the page never shows it again. The demo has no field, because nobody has to give a page of the web a key. -->
<script setup lang="ts">
import type { MenuItem, RowParts } from '../ui'
import { computed, ref } from 'vue'
import { isBusy, useRun, useSaveNexusKey } from '../service'
import { UiAvatar, UiButton, UiField, UiMore, UiRow, UiStatus, UiTag } from '../ui'
import { changes } from './change'
import { endOf } from './jobRun'

const PARTS: RowParts = {
  lead: '40px',
  tags: 'max-content',
  acts: 'max-content',
  menu: true,
}
const KEY: RowParts = { lead: '40px', acts: '420px' }
const PLACES = { environment: 'the environment', keyring: 'the keyring', file: 'a file' }
const check = useRun('account_nexus_key_status')
const busy = computed(() => isBusy(check.value.phase))
const saveKey = useSaveNexusKey()
const typed = ref('')
const saving = useRun('account_nexus_key_set')
const isSaving = computed(() => isBusy(saving.value.phase))
/* a key that was saved after the last check: what the check said is about another one */
const saved = computed(() => (saving.value.endedAt ?? 0) >= (check.value.endedAt ?? 0)
  ? saving.value.value
  : null)
function save(): void {
  const key = typed.value.trim()
  if (!key || isSaving.value) return
  typed.value = ''
  void saveKey?.(key)
}
const wrong = computed(() => {
  const end = endOf(saving.value)
  return end?.kind === 'err' && !typed.value
    ? end.why
    : undefined
})
const known = computed(() => saved.value
  ? null
  : check.value.value)
const account = computed(() => known.value?.account ?? null)
const line = computed(() => {
  const end = endOf(check.value)
  if (saved.value) {
    return saved.value.used === 'environment'
      ? 'The key is saved, but the one in the environment is used instead.'
      : `The key is saved in ${PLACES[saved.value.used]}. Check it to see your account.`
  }
  if (end?.kind === 'err') return end.text
  if (!known.value) return 'Check your key to see your account.'
  if (!known.value.place) {
    return `There is no key. ${saveKey
      ? 'Save yours below.'
      : 'Save yours with raul account nexus-key set in a terminal.'}`
  }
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
  <UiRow v-if="saveKey" :parts="KEY" tall name="Your key" sub="You make it on the page of your account at Nexus Mods. Raul keeps it where only you can read it, and never shows it.">
    <template #acts>
      <UiField id="nexusKey" v-model="typed" label="Paste the key" type="password" compact reveal :dis="isSaving" :error="wrong" @enter="save" />
      <UiButton label="Save" :busy="isSaving" :dis="!typed.trim()" @click="save" />
    </template>
  </UiRow>
</template>
