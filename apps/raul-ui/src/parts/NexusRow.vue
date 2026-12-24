<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The Nexus Mods account as one tall row, the same in Settings and in Setup's Mods step. Without a key: what a key does,
     where to get one, and the field (the key is checked by itself once typing stops). With a key: who it is, the plan as
     a chip, one line of what that means, and a menu to check, replace or remove the key. -->
<script setup lang="ts">
import type { MenuItem, RowParts } from '../ui'
import { computed, ref, watch } from 'vue'
import { act, G, inp, tick } from '../made-up'
import { UiAvatar, UiButton, UiField, UiLink, UiMore, UiRow, UiStatus, UiTag } from '../ui'

type Tone = '' | 'ok' | 'info' | 'warn'
const KEY: RowParts = { lead: '40px', acts: 'max-content' }
const ACCOUNT: RowParts = { lead: '40px', tags: 'max-content', menu: true }
const draft = ref('')
const v = computed(() => {
  tick()
  const { NX } = G
  const n = G.nxState()
  const ck = n.check
  const ph = NX.phase
  const has = G.nxHas()
  const env = G.nxEnv()
  const plan: [label: string, tone: Tone, icon?: string] = ck === 'premium'
    ? ['Premium', 'ok', 'star']
    : ck === 'free'
      ? ['Free', 'info']
      : ck === 'refused' || ck === 'offline'
        ? ['Not checked', 'warn']
        : ['Key saved', '']
  const what = ck === 'premium'
    ? 'Every Nexus mod downloads by itself'
    : ck === 'free'
      ? 'Free account: you open each mod page, the file is picked up'
      : ck === 'refused'
        ? 'Nexus refused this key'
        : ck === 'offline'
          ? 'No connection to Nexus. The key is kept'
          : 'Not checked yet'
  const items: MenuItem[] = [
    {
      label: 'Check now',
      icon: 'refresh',
      run: () => act('nxCheck', ''),
      dis: !!ph,
    },
    {
      label: 'Replace key',
      icon: 'edit',
      run: () => act('nxReplace', 'yes'),
      dis: env,
    },
    {
      label: 'Remove key…',
      icon: 'trash',
      run: () => act('nxRemove', ''),
      danger: true,
      dis: env,
    },
    { sep: true },
    {
      label: 'Kept in',
      note: G.nxKept()[0],
      icon: env ? 'lock' : 'key',
      dis: true,
    },
  ]
  return {
    mode: ph === 'saving'
      ? 'saving'
      : !has || NX.replacing
          ? 'key'
          : 'account',
    replacing: !!NX.replacing,
    checking: ph === 'checking',
    name: n.user || 'Nexus account',
    plan,
    line: [
      what,
      n.left
        ? `${n.left.h} requests left this hour`
        : '',
    ].filter(Boolean).join(' · '),
    items,
  }
})
/* the field starts empty every time it shows */
watch(() => v.value.mode, () => {
  draft.value = ''
})
function typed(value: string | undefined): void {
  draft.value = value ?? ''
  inp('nxKey', draft.value)
}
</script>

<template>
  <UiRow v-if="v.mode === 'saving'" :parts="KEY" tall name="Nexus Mods" sub="Checking your key…">
    <template #lead><UiAvatar icon="key" /></template>
    <template #acts><UiStatus kind="run" label="Checking…" /></template>
  </UiRow>
  <UiRow v-else-if="v.mode === 'key'" :parts="KEY" tall name="Nexus Mods">
    <template #lead><UiAvatar icon="key" /></template>
    <template #sub>
      A Premium account downloads every mod by itself; without one you open each page.
      <UiLink label="Get your key" @click="act('nxLink')" />
    </template>
    <template #acts>
      <UiField
        id="nxSet" compact :model-value="draft" label="Paste your Nexus key" type="password" icon="key"
        @update:model-value="typed" @enter="act('nxSave')"
      />
      <UiButton v-if="v.replacing" kind="ghost" sm label="Cancel" @click="act('nxReplace', 'no')" />
    </template>
  </UiRow>
  <UiRow v-else :parts="ACCOUNT" tall :sub="v.line">
    <template #lead><UiAvatar :name="v.name" /></template>
    <template #name>{{ v.name }}</template>
    <template #tags>
      <UiStatus v-if="v.checking" kind="run" label="Checking…" />
      <UiTag v-else :label="v.plan[0]" :tone="v.plan[1]" :icon="v.plan[2]" />
    </template>
    <template #menu><UiMore :items="v.items" title="More: check, replace or remove the key" /></template>
  </UiRow>
</template>
