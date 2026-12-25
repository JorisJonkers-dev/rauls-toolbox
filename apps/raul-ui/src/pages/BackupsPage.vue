<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- Backups and saves, built only from the shared components: the backups of the lists of the open profile, and its saves with
     their backups. Each list is a part of its own. -->
<script setup lang="ts">
import { ref } from 'vue'
import CopiesPart from '../parts/backups/CopiesPart.vue'
import SavesPart from '../parts/backups/SavesPart.vue'
import SnapshotsPart from '../parts/backups/SnapshotsPart.vue'
import { changeProfile, useOpened } from '../parts/opened'
import PageWait from '../parts/PageWait.vue'
import { UiButton, UiPage, UiPageBar } from '../ui'

const opened = useOpened()
const tab = ref('lists')
function make(): void {
  changeProfile(opened, 'backup_create', {}, 'Make a backup now?', {
    ok: 'Make it',
    questions: [
      { param: 'with_saves', label: 'Copy the saves too', help: 'It takes more room on the disk.' },
    ],
  })
}
function clean(): void {
  changeProfile(opened, 'backup_prune', {}, 'Remove old backups?', {
    ok: 'Remove them',
    danger: true,
    note: 'There is no undo for this. The newest ones stay, one for each recent day, and every backup that you keep.',
  })
}
const copy = (): void => changeProfile(opened, 'saves_backup', {}, 'Copy the saves to a backup?', { ok: 'Copy them' })
</script>

<template>
  <UiPage id="backups">
    <template #bar>
      <UiPageBar
        v-model:tab="tab" icon="drive" :title="opened.of ? `Backups of ${opened.of.profile}` : 'Backups and saves'"
        :tabs="[['lists', 'Backups'], ['saves', 'Saves']]"
      >
        <template #actions>
          <UiButton v-if="tab === 'saves'" kind="primary" icon="plus" label="Back up the saves…" :dis="!opened.of" @click="copy" />
          <template v-else>
            <UiButton kind="ghost" icon="trash" label="Remove old ones…" :dis="!opened.of" @click="clean" />
            <UiButton kind="primary" icon="plus" label="Make a backup…" :dis="!opened.of" @click="make" />
          </template>
        </template>
      </UiPageBar>
    </template>

    <PageWait v-if="opened.wait" :wait="opened.wait" />
    <template v-else-if="tab === 'saves'">
      <SavesPart />
      <CopiesPart />
    </template>
    <SnapshotsPart v-else />
  </UiPage>
</template>
