<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- A name to type: a new profile or group, a rename, a copy. The legacy state holds the text and checks it (a name that
     exists is refused with its message under the field); Enter does what the main button does. -->
<script setup lang="ts">
import { computed } from 'vue'
import { act, G, inp, tick } from '../made-up'
import { UiButton, UiDialog, UiField, UiText } from '../ui'

/* a copy: the legacy state is a plain object, so a change inside it is seen only when the copy differs */
const d = computed(() => {
  tick()
  const x = G.U.dlg
  return x
    ? {
        title: x.title ?? '',
        label: x.label ?? 'Name',
        v: x.v ?? '',
        err: x.err ?? '',
        ok: x.ok ?? 'OK',
        extra: x.extra ?? '',
      }
    : null
})
</script>

<template>
  <UiDialog v-if="d" :title="d.title" @close="act('dlgClose')">
    <UiField
      id="nameIn" k="nameIn" :label="d.label" :model-value="d.v" :error="d.err" :max="40"
      @update:model-value="inp('dlgName', $event ?? '')"
    />
    <UiText v-if="d.extra" spacing="block" :text="d.extra" />
    <template #actions>
      <UiButton kind="ghost" label="Cancel" act="dlgClose" />
      <UiButton kind="primary" :label="d.ok" act="nameOk" :dis="!d.v.trim()" data-tour="name-ok" />
    </template>
  </UiDialog>
</template>
