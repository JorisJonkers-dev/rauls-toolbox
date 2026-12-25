<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The trash of the instance: how much it holds and how long that is kept, and emptying it. -->
<script setup lang="ts">
import type { KvItem } from '../ui'
import { computed } from 'vue'
import { changes } from '../parts/change'
import { waitOf } from '../parts/opened'
import PageWait from '../parts/PageWait.vue'
import { useRead } from '../parts/reads'
import { plural, sizeOf } from '../parts/words'
import { UiButton, UiDialog, UiKv, UiText } from '../ui'

const p = defineProps<{ instance: string }>()
const emit = defineEmits<{ close: [] }>()
const trash = useRead('instance_trash', () => ({ instance: p.instance }))
const items = computed((): KvItem[] => {
  const t = trash.value
  return t
    ? [
        ['Size', `${sizeOf(t.bytes)} in ${plural(t.files, 'file')}`],
        ['Undo', `${plural(t.changes, 'change')} can be taken back`],
        ['Kept', `${plural(t.days, 'day')}, and the last ${plural(t.keep, 'change')} of each profile however old`],
        [
          'Due to go',
          t.due.length
            ? t.due.map((one) => `${one.about} · ${sizeOf(one.bytes)}`)
            : 'Nothing',
        ],
        ...(t.left_alone.length
          ? [
['Left alone', t.left_alone] satisfies KvItem,
            ]
          : []),
      ]
    : []
})
function ask(job: 'instance_trash_clean' | 'instance_trash_empty', title: string, danger: boolean): void {
  void changes.ask({
    job,
    request: { instance: p.instance },
    title,
    ok: 'Delete',
    danger,
  })
}
</script>

<template>
  <UiDialog title="Trash" size="wide" @close="emit('close')">
    <UiText spacing="block" text="What a change removes or replaces goes here, so that Undo can put it back." />
    <UiKv v-if="trash.value" :items="items" />
    <PageWait v-else :wait="waitOf(trash)" />
    <template #actions>
      <UiButton
        v-if="trash.value?.due.length" kind="ghost" label="Delete what is due…"
        @click="ask('instance_trash_clean', 'Delete what is due to go?', false)"
      />
      <UiButton
        kind="ghost" icon="trash" label="Empty the trash…" :dis="!trash.value?.files"
        @click="ask('instance_trash_empty', 'Empty the trash?', true)"
      />
      <UiButton kind="primary" label="Close" @click="emit('close')" />
    </template>
  </UiDialog>
</template>
