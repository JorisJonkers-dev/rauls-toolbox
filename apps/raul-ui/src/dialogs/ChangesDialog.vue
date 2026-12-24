<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The unsaved changes of a profile, by kind, with Undo on each line, and then the choice: save to the current version,
     create a new one (a name to type) or discard. Nothing is a version until it is saved. -->
<script setup lang="ts">
import { computed } from 'vue'
import { act, G, inp, tick } from '../made-up'
import { UiButton, UiDialog, UiField, UiGroup, UiRow, UiText } from '../ui'

/* a copy: the legacy state is a plain object, so a change inside it is seen only when the copy differs */
const m = computed(() => {
  tick()
  const d = G.U.dlg
  return d
    ? {
        ...G.changesModel(d),
      }
    : null
})
function say(from: string | undefined, to: string): string {
  return from
    ? `${from} → ${to}`
    : to
}
</script>

<template>
  <UiDialog v-if="m && m.step === 'name'" title="Create new version" @close="act('dlgClose')">
    <UiText spacing="block" :text="`The current mods and order are kept under this name. ${m.version} stays as it was.`" />
    <UiField
      id="vcIn" k="vcIn" label="Name" :model-value="m.name" :error="m.err" :max="40"
      @update:model-value="inp('vcName', $event ?? '')"
    />
    <template #actions>
      <UiButton kind="ghost" label="Back" act="vCreateBack" />
      <UiButton kind="primary" label="Create" act="vCreateOk" :dis="!m.name.trim()" k="dlgok" />
    </template>
  </UiDialog>
  <UiDialog v-else-if="m" :title="`Changes to ${m.profile}`" size="wide" @close="act('dlgClose')">
    <UiText v-if="!m.groups.length" spacing="block" text="No changes left." />
    <UiGroup
      v-for="g in m.groups" :key="g.kind" :title="`${g.kind} (${g.lines.length})`" :open="g.open"
      @update:open="act('vcFold', g.kind)"
    >
      <UiRow
        v-for="l in g.lines" :key="l.name + l.to" :name="l.name" :meta="[say(l.from, l.to)]" :mw="['260px']" acts aw="32px"
      >
        <template v-if="l.undo" #acts>
          <UiButton kind="ghost" icon="undo" title="Undo this change" act="vlineUndo" :arg="l.undo" />
        </template>
      </UiRow>
    </UiGroup>
    <template #actions>
      <template v-if="m.groups.length">
        <UiButton kind="ghost" label="Discard all" act="vDiscard" />
        <UiButton kind="sec" label="Create new version…" act="vCreateStart" data-tour="version-create-start" />
        <UiButton kind="primary" icon="check" :label="`Save to ${m.version}`" act="vSaveCur" k="dlgok" />
      </template>
      <UiButton v-else kind="primary" label="Close" act="dlgClose" k="dlgok" />
    </template>
  </UiDialog>
</template>
