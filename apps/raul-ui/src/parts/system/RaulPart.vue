<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- Raul itself: its version, whether this copy can update itself, a look for a newer release with what is new in it, the download, the
     install, and the way back. It asks the net only when somebody presses the button. -->
<script setup lang="ts">
import type { RowParts } from '../../ui'
import { computed } from 'vue'
import { isBusy, plainText, useRun } from '../../service'
import { UiButton, UiDetail, UiGroup, UiIcon, UiJobCard, UiNotice, UiRow } from '../../ui'
import { changes } from '../change'
import { barOf, endOf } from '../jobRun'
import { waitOf } from '../opened'
import PageWait from '../PageWait.vue'
import { useRead } from '../reads'

const ROW: RowParts = { lead: '24px', acts: 'max-content' }
const status = useRead('update_status', () => ({}))
const look = useRun('update_check')
const getting = useRun('update_download')
const busy = computed(() => isBusy(getting.value.phase))
/* What the last look says about the version that runs now: that version can have changed since then. After an install it is one of the
   found ones, and those before it are newer. After going back it is another one, so nothing is said until the next look. */
const found = computed(() => {
  const value = look.value.value
  const now = status.value?.current
  if (!value || value.current === now) return value
  const here = value.newer.findIndex((one) => one.version === now)
  if (here < 0) return undefined
  const newer = value.newer.slice(0, here)
  return { ...value, newer }
})
const newer = computed(() => found.value?.newer ?? [])
const answer = computed(() => {
  const end = endOf(look.value)
  if (end?.kind === 'err') return { kind: 'err' as const, text: 'The releases could not be read', why: end.why }
  if (!found.value || newer.value.length) return null
  return found.value.compared
    ? { kind: 'ok' as const, text: 'You have the newest release', why: undefined }
    : { kind: 'info' as const, text: 'This copy is no release, so it is not compared with them', why: undefined }
})
const failed = computed(() => {
  const end = endOf(getting.value)
  return end?.kind === 'err'
    ? end
    : null
})
const sub = computed(() => {
  const at = status.value
  if (at?.ready) return `${at.ready} is downloaded. Install it, and the next start of Raul uses it.`
  return at?.reason
    ? plainText(at.reason)
    : 'This copy can update itself.'
})
function download(): void {
  return void changes.ask({
    job: 'update_download',
    request: {},
    title: 'Get the newest release?',
    ok: 'Get it',
    long: true,
  })
}
</script>

<template>
  <PageWait v-if="!status.value" :wait="waitOf(status)" />
  <template v-else>
    <UiJobCard v-if="busy" kind="refresh" title="Getting the new release" :bar="barOf(getting.value)" note="The version that you have stays in place.">
      <template #action><UiButton kind="ghost" label="Cancel" @click="getting.cancel()" /></template>
    </UiJobCard>
    <UiNotice v-else-if="failed" kind="err" text="The new release was not downloaded" :details="failed.why">
      <template #action><UiButton kind="ghost" label="Try again…" @click="download" /></template>
    </UiNotice>
    <UiGroup title="Raul’s Toolbox" :parts="ROW" :foldable="false">
      <UiRow :name="`Version ${status.value.current}`" :sub="sub" acts>
        <template #lead><UiIcon name="versions" /></template>
        <template #acts>
          <UiButton
            v-if="status.value.previous" kind="ghost" sm icon="undo" :label="`Go back to ${status.value.previous}…`"
            @click="changes.ask({ job: 'update_rollback', request: {}, title: `Go back to ${status.value.previous}?`, ok: 'Go back' })"
          />
          <UiButton kind="ghost" sm icon="refresh" label="Look for a newer one" :busy="isBusy(look.value.phase)" @click="look.start({})" />
          <UiButton
            v-if="status.value.ready" kind="primary" sm icon="dl" :label="`Install ${status.value.ready}…`"
            @click="changes.ask({ job: 'update_install', request: {}, title: `Install ${status.value.ready}?`, ok: 'Install' })"
          />
          <UiButton v-else-if="newer[0] && status.value.updatable" kind="primary" sm icon="dl" :label="`Get ${newer[0].version}…`" :dis="busy" @click="download" />
        </template>
      </UiRow>
      <UiNotice v-if="answer" :kind="answer.kind" inline :text="answer.text" :details="answer.why" />
      <UiRow v-for="one in newer" :key="one.version" :name="one.version" :sub="one.published || undefined" open>
        <template #lead><UiIcon name="star" /></template>
        <template #detail>
          <UiDetail title="What is new" :items="one.notes.map((part) => [part.part, part.lines.map(plainText)])" />
        </template>
      </UiRow>
    </UiGroup>
  </template>
</template>
