<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The details of a notice that the legacy pages register: its text, Copy details and Open log when it is an error,
     the extra buttons, and Close. -->
<script setup lang="ts">
import { computed } from 'vue'
import { act, G, tick } from '../made-up'
import { UiButton, UiDialog, UiText } from '../ui'

const m = computed(() => {
  tick()
  const d = G.U.dlg
  return d
    ? G.noticeModel(d)
    : null
})
</script>

<template>
  <UiDialog v-if="m" :title="m.title" @close="act('dlgClose')">
    <UiText spacing="block" :text="m.text" />
    <template #actions>
      <template v-if="m.copy">
        <UiButton kind="ghost" icon="copy" label="Copy details" act="copyDetails" :arg="m.copy" />
        <UiButton kind="ghost" icon="term" label="Open log" act="openLog" />
      </template>
      <UiButton
        v-for="(a, i) in m.acts" :key="i" :kind="a.k === 'danger' ? 'primary' : a.k" :danger="a.k === 'danger'" :icon="a.icon || undefined" :label="a.label" :act="a.act"
        :arg="a.arg" :k="a.key || undefined"
      />
      <UiButton :kind="m.acts.length ? 'ghost' : 'primary'" label="Close" act="dlgClose" k="dlgok" />
    </template>
  </UiDialog>
</template>
