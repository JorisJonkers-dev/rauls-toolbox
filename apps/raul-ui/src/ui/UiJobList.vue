<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The job card's item list (approved: download job card A, Get the mods C). Every item of the run in one list that scrolls;
     the running item is marked and the list scrolls to it whenever a new one starts. Each row is the list row with a name,
     one muted line (meta) and the right-hand column, which is the #end slot: a status, a bar or the row's buttons. -->
<script setup lang="ts" generic="T extends JobItem">
import { nextTick, onMounted, ref, watch } from 'vue'
import { providePlace } from './context'
import UiRow from './UiRow.vue'

/* buttons: the item's end column holds buttons, at its end */
export interface JobItem { name: string; meta?: string | undefined; buttons?: boolean | undefined }
const p = withDefaults(defineProps<{
  items: T[]
  cur: number
  label: string
  endWidth?: string | undefined
}>(), { endWidth: '260px' })
const box = ref<HTMLElement | null>(null)
/* the rows of the job card are higher than a list row */
providePlace('jobs')

function follow(): void {
  const el = box.value?.children[p.cur]
  if (box.value && el instanceof HTMLElement)
    box.value.scrollTop = Math.max(0, el.offsetTop - el.offsetHeight)
}
onMounted(follow)
watch(() => p.cur, () => nextTick(follow))
</script>

<template>
  <div ref="box" class="ui-joblist" tabindex="0" :aria-label="label">
    <UiRow
      v-for="(it, i) in items" :key="i" :name="it.name" :meta="[it.meta ?? '']" :mw="['220px']" bar :bw="endWidth" :bar-end="it.buttons"
      :cls="i === cur ? 'ui-jnow' : ''"
    >
      <template #bar><slot name="end" :item="it" :index="i" /></template>
    </UiRow>
  </div>
</template>

<style>
/* the list scrolls inside the card: five rows high, smooth to the running one */
.ui-joblist {
  position: relative;
  display: flex;
  flex-direction: column;
  gap: 0;
  max-height: calc(5 * 44px);
  margin: 8px 0 0;
  overflow-y: auto;
  overscroll-behavior: contain;
  scroll-behavior: smooth;
}
</style>
