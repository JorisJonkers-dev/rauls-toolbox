<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The bug report: the steps and the address of the form, as the job says them, and the file that goes with it. Where the file goes is
     typed here; what goes in is the plan of the job, so nothing is written before the player has seen it. Nothing is sent. -->
<script setup lang="ts">
import type { Of } from '../parts/opened'
import { computed, ref } from 'vue'
import { changes } from '../parts/change'
import { waitOf } from '../parts/opened'
import PageWait from '../parts/PageWait.vue'
import { useRead } from '../parts/reads'
import { plainText } from '../service'
import { UiButton, UiDialog, UiField, UiKv, UiLines, UiNotice } from '../ui'

const p = defineProps<{ of: Of | null; folder: string }>()
const emit = defineEmits<{ close: [] }>()
const about = useRead('report_bug', () => ({}))
/* the step that names a command is what this dialog does */
const steps = computed(() => (about.value?.steps ?? []).map((step) => step.includes('raul report bundle')
  ? 'make the file below: it has the versions, the lists of the instance and the last logs'
  : plainText(step)))

/* a name of its own each time: a file that is there is never replaced */
const now = new Date()
const two = (n: number): string => String(n).padStart(2, '0')
const name = `raul-report-${now.getFullYear()}${two(now.getMonth() + 1)}${two(now.getDate())}-${two(now.getHours())}${two(now.getMinutes())}.zip`
const slash = p.folder.includes('\\')
  ? '\\'
  : '/'
const out = ref(p.folder && `${p.folder}${slash}${name}`)
const file = ref('')
function make(): void {
  void changes.ask({
    job: 'report_bundle',
    request: {
      ...p.of,
      out: out.value.trim(),
    },
    title: 'Make this file?',
    ok: 'Make it',
    questions: [
      {
        param: 'hide_names',
        label: 'Leave out the names of mods and plugins',
        help: 'A word stands in for each, the same one each time.',
      },
    ],
    done: (made) => {
      file.value = made.file
    },
  })
}
</script>

<template>
  <UiDialog title="Report a bug" size="wide" @close="emit('close')">
    <PageWait v-if="!about.value" :wait="waitOf(about)" />
    <template v-else>
      <UiLines :lines="steps" label="What to do" />
      <UiField id="bugForm" :model-value="about.value.address" label="Address of the form" ro mono />
      <UiKv :items="[['Version', about.value.version], ['System', about.value.system]]" />
      <UiNotice v-if="file" kind="ok" inline text="The file is made. Nothing was sent." :details="`Look through it before you give it to anybody: ${file}`" />
      <UiField v-else id="bugOut" v-model="out" label="Write the file to" hint="The whole path, with the name of the file. What goes in is shown before it is written." mono />
    </template>
    <template #actions>
      <UiButton kind="ghost" label="Close" @click="emit('close')" />
      <UiButton v-if="!file" kind="primary" icon="archive" label="See what goes in…" :dis="!about.value || !out.trim()" @click="make" />
    </template>
  </UiDialog>
</template>
