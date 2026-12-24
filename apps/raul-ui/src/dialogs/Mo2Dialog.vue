<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- Import a Mod Organizer 2 profile as a new Instance (the first-run wizard's profile step): pick the folder, the profile
     and whether every file is copied; then the work, the files that disagree, the failure, or what was imported. -->
<script setup lang="ts">
import { computed } from 'vue'
import { act, G, inp, tick } from '../made-up'
import { clockBar } from '../parts/jobs'
import Mo2Finds from '../parts/Mo2Finds.vue'
import { UiButton, UiCheckbox, UiDialog, UiKv, UiNotice, UiPickList, UiRow, UiRows, UiSelect, UiStatus, UiText, UiTimeBar } from '../ui'

const m = computed(() => {
  tick()
  const d = G.U.dlg
  return d
    ? G.mo2Model(d)
    : null
})
const bar = computed(() => m.value?.job && m.value.line
  ? clockBar(m.value.job, m.value.line)
  : null)
</script>

<template>
  <UiDialog v-if="m && m.step === 'form'" title="Import from Mod Organizer 2" @close="act('dlgClose')">
    <UiText spacing="block" text="Pick your Mod Organizer 2 folder. It is only read: nothing in it changes." />
    <UiPickList
      :model-value="m.sel ?? null" label="Mod Organizer 2 folders" scroll
      :items="(m.dirs ?? []).map((x) => ({ id: x.id, icon: 'folder', title: x.title, sub: x.sub, path: true }))"
      @update:model-value="act('mo2Sel', $event ?? '')" @choose="act('mo2Go')"
    />
    <UiKv v-if="m.profiles?.length" :items="[['Profile', '']]">
      <template #value-Profile>
        <UiSelect label="Profile" :model-value="m.prof ?? ''" :opts="m.profiles" @update:model-value="inp('mo2Prof', $event)" />
      </template>
    </UiKv>
    <UiRows>
      <UiRow
        name="Copy every file" sub="Off: files are hard-linked where they can be, so they take no extra space. On: every file is copied."
        lead click tall @open="act('mo2Copy')"
      >
        <template #lead>
          <UiCheckbox label="Copy every file" :model-value="m.copy" @update:model-value="act('mo2Copy')" />
        </template>
      </UiRow>
    </UiRows>
    <UiNotice v-if="m.err" kind="err" text="Nothing was imported" :details="m.err" />
    <template #actions>
      <UiButton kind="ghost" label="Cancel" act="dlgClose" />
      <UiButton kind="primary" icon="dl" label="Import" act="mo2Go" k="dlgok" />
    </template>
  </UiDialog>
  <UiDialog v-else-if="m && m.step === 'busy'" title="Importing from Mod Organizer 2" @close="act('dlgClose')">
    <UiStatus kind="run" :label="m.stage ?? ''" />
    <UiTimeBar v-if="bar" v-bind="bar" />
    <UiText spacing="block" text="MO2 is only read. If a step fails, the new Instance is removed again." />
    <template #actions><UiButton kind="ghost" label="Cancel" act="mo2Cancel" /></template>
  </UiDialog>
  <UiDialog v-else-if="m && m.step === 'disagree'" title="The profile files disagree" @close="act('dlgClose')">
    <UiNotice
      kind="err" icon="err" inline text="Nothing was written"
      details="Fix these in Mod Organizer 2, or pick another profile, then try again."
    />
    <Mo2Finds :finds="m.finds ?? []" />
    <template #actions><UiButton kind="primary" label="Back" act="mo2Again" k="dlgok" /></template>
  </UiDialog>
  <UiDialog v-else-if="m && m.step === 'failed'" title="The import stopped" @close="act('dlgClose')">
    <UiNotice kind="err" icon="err" inline text="Nothing was kept" :details="m.err" />
    <template #actions><UiButton kind="primary" label="Back" act="mo2Again" k="dlgok" /></template>
  </UiDialog>
  <UiDialog v-else-if="m" :title="m.title ?? ''" @close="act('dlgClose')">
    <UiNotice kind="ok" icon="ok" inline :text="m.text ?? ''" :details="m.details" />
    <template v-if="m.left?.length">
      <UiText text="Left out or not mapped" spacing="tight" />
      <Mo2Finds :finds="m.left" />
    </template>
    <UiText spacing="block" text="Setup continues with this profile. MO2 was not changed." />
    <template #actions><UiButton kind="primary" icon="check" label="Use this profile" act="mo2Use" k="dlgok" /></template>
  </UiDialog>
</template>
