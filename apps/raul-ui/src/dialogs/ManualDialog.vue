<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The manual download wizard: the run of a collection's downloads, the same list as Setup's Mods step and the
     Collections page (every mod says Manual, the version it needs, Open page, Choose file), the folder the Toolbox
     watches, and Back, Skip or Next, Install now. Closing keeps the work. -->
<script setup lang="ts">
import { computed } from 'vue'
import { act, G, tick } from '../made-up'
import DownloadRun from '../parts/DownloadRun.vue'
import { UiButton, UiDialog, UiFolder, UiQuestion } from '../ui'

const m = computed(() => {
  tick()
  const d = G.U.dlg
  return d
    ? G.mdwDlgModel(d)
    : null
})
</script>

<template>
  <UiDialog
    v-if="m && m.run" :title="m.title" size="wide" :chip="m.step || undefined" closable @close="act('dlgClose')"
  >
    <UiQuestion v-if="m.summary" :icon="m.summary.icon" :q="m.summary.q" :sub="m.summary.sub" />
    <DownloadRun
      :title="m.run.title" icon="hand" sub="Open a page, download the mod, the Toolbox picks it up" :note="m.run.right"
      :items="m.run.items" fit="tall" open="mdwOpenPage" choose="mdwChoose" get="nxOne"
    >
      <UiFolder
        id="mdwf" label="Downloads folder · the Toolbox picks the files up here" :path="m.run.folder" state="ok"
        @commit="act('mdwFolder')" @browse="act('mdwFolder')" @open="act('mdwFolder')"
      />
      <template v-if="m.batch" #acts>
        <UiButton
          kind="primary" sm icon="ext" :label="m.batch.todo ? `Open ${m.batch.todo} ${m.batch.todo === 1 ? 'page' : 'pages'}` : 'Open the pages again'"
          act="mdwOpenBatch"
        />
      </template>
    </DownloadRun>
    <template #actions>
      <UiButton v-if="m.back" kind="ghost" icon="back" label="Back" act="mdwBack" />
      <UiButton
        :kind="m.next.k" :icon="m.next.icon || undefined" :label="m.next.label" :act="m.next.act" :dis="m.next.dis"
        k="dlgok"
      />
    </template>
  </UiDialog>
</template>
