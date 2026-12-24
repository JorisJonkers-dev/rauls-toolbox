<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The one confirmation: a question, a sentence, what it will do (sentences and lists of rows), Cancel and the button
     that does it (red when it deletes). Every "Delete …?", "Go back to …?", "Quit …?" is this dialog with its data. -->
<script setup lang="ts">
import { computed } from 'vue'
import { act, G, tick } from '../made-up'
import { UiButton, UiDialog, UiRow, UiRows, UiStatus, UiText } from '../ui'

const m = computed(() => {
  tick()
  const d = G.U.dlg
  return d
    ? G.confirmModel(d)
    : null
})
</script>

<template>
  <UiDialog v-if="m" :title="m.title" @close="act('dlgClose')">
    <UiText v-if="m.text" spacing="block" :text="m.text" />
    <template v-for="(part, i) in m.more" :key="i">
      <UiText v-if="'p' in part" :text="part.p" spacing="tight" />
      <UiRows v-else spaced :scroll="part.scroll" :label="part.label">
        <UiRow
          v-for="(r, j) in part.rows" :key="j" :name="r.name" :sub="r.sub" :meta="r.tag || r.note ? [r.note ?? ''] : []"
          :mw="['290px']"
        >
          <template v-if="r.tag" #meta0><UiStatus :kind="r.tag[1]" :label="r.tag[0]" /></template>
        </UiRow>
      </UiRows>
    </template>
    <template #actions>
      <UiButton kind="ghost" :label="m.cancel" :act="m.cancelAct" :arg="m.cancelArg" />
      <UiButton kind="primary" :danger="m.danger" :label="m.ok" :act="m.act" :arg="m.arg" k="dlgok" data-tour="confirm-ok" />
    </template>
  </UiDialog>
</template>
