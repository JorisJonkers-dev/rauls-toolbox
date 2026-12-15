<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- A download run: the bar of the run, then one boxed row per mod. It has no box of its own: it sits in a card. Every
     row ends in the same three columns, so automated and manual runs line up: a small bar (only while the mod comes in),
     the state in a fixed width, then the row's buttons. Automated mods go Queued, Downloading, Downloaded by themselves.
     A manual mod has Open page on its row, any of them and several at once; once its page is open it shows In your
     browser until the file is picked up. The folder button picks the file by hand. Emits open (id, behind) and choose (id): behind is true for a Ctrl, Cmd or
     middle click, which opens the page in a background tab so the person stays here and opens the next one. -->
<script setup lang="ts">
import type { RowParts } from './grid'
import { computed, nextTick, ref, watch } from 'vue'
import PlaceScope from './internal/PlaceScope.vue'
import UiBar from './UiBar.vue'
import UiButton from './UiButton.vue'
import UiIcon from './UiIcon.vue'
import UiRow from './UiRow.vue'
import UiRows from './UiRows.vue'
import UiStatus from './UiStatus.vue'
import UiTimeBar from './UiTimeBar.vue'

export interface RunItem {
  id: string
  name: string
  meta: string
  st: 'done' | 'idle' | 'running' | 'queued' | 'paused' | 'now' | 'needs' | 'waiting' | 'wrong' | 'skipped'
  p: number | null
  /* why the row stands as it does, in place of its meta: which version is needed and which came */
  why?: string | undefined
  /* downloaded by Raul (Nexus Premium), not by the person */
  auto?: boolean | undefined
}
/* plain: only the bar, no line of text under it; the caller shows the count elsewhere (a card short of height) */
const p = defineProps<{
  items: RunItem[]
  note?: string | undefined
  plain?: boolean | undefined
  /* a head row over the bar: what this list is, with its buttons (slot acts) on the right */
  title?: string | undefined
  sub?: string | undefined
  icon?: string | undefined
  /* how tall the list may grow before it scrolls: the room its place has (default: in a dialog or job card) */
  fit?: 'tall' | 'mid' | undefined
}>()
const emit = defineEmits<{ open: [id: string, behind: boolean]; choose: [id: string]; get: [id: string] }>()
function open(id: string, e: MouseEvent): void {
  if (e.button > 1) return
  emit('open', id, e.ctrlKey || e.metaKey || e.button === 1)
}
const done = computed(() => p.items.filter((x) => x.st === 'done' || x.st === 'skipped').length)
const PARTS: RowParts = { acts: '344px' }
const HEAD: RowParts = { lead: '24px', acts: 'max-content' }
const box = ref<HTMLElement | null>(null)
/* the row that downloads now sits in the middle of the list; the first and the last few cannot, the list ends there */
watch(() => p.items.findIndex((x) => x.st === 'running'), (i) => {
  nextTick(() => {
    const el = box.value
    const row = el?.querySelectorAll('.mrow')[i]
    if (!el || !(row instanceof HTMLElement)) return
    const top = row.getBoundingClientRect().top - el.getBoundingClientRect().top + el.scrollTop
    el.scrollTo({ top: top - (el.clientHeight - row.offsetHeight) / 2, behavior: 'smooth' })
  })
}, { immediate: true })
</script>

<template>
  <div class="ui-run">
    <UiRows v-if="title">
      <UiRow :parts="HEAD" :name="title" :sub="sub">
        <template #lead><UiIcon :name="icon ?? 'dl'" :size="18" /></template>
        <template #acts><slot name="acts" /></template>
      </UiRow>
    </UiRows>
    <PlaceScope place="panel"><slot /></PlaceScope>
    <UiBar v-if="plain" :segs="[['ok', done]]" :total="Math.max(1, items.length)" />
    <UiTimeBar
      v-else :segs="[['ok', done]]" :total="Math.max(1, items.length)" :left="`${done} of ${items.length} downloaded`"
      :centre="`${Math.round(100 * done / Math.max(1, items.length))} %`" :right="note"
    />
    <div ref="box" class="ui-run-list" :class="fit && `ui-fit-${fit}`" tabindex="0" aria-label="Mods of this run">
      <PlaceScope place="run">
      <UiRows>
        <UiRow v-for="x in items" :key="x.id" :parts="PARTS" :name="x.name" :note="x.why || x.meta">
          <template #acts>
            <span class="ui-run-cols">
              <span class="ui-run-b">
                <UiBar v-if="x.st === 'running'" :p="x.p ?? 0" />
                <UiBar v-else-if="x.st === 'waiting'" tone="ind" />
              </span>
              <span class="ui-run-s">
                <UiStatus v-if="x.st === 'done'" kind="ok" label="Downloaded" />
                <UiStatus v-else-if="x.st === 'running'" kind="dling" :label="`Downloading ${Math.round(100 * (x.p ?? 0))} %`" />
                <UiStatus v-else-if="x.st === 'waiting'" kind="dling" label="In your browser" />
                <UiStatus v-else-if="x.st === 'queued'" kind="wait" label="Queued" />
                <UiStatus v-else-if="x.st === 'idle'" kind="off" label="Not downloaded" />
                <UiStatus v-else-if="x.st === 'paused'" kind="wait" label="Paused" />
                <UiStatus v-else-if="x.st === 'skipped'" kind="off" label="Skipped" />
                <UiStatus v-else-if="x.st === 'wrong'" kind="warn" label="Wrong version" :title="x.why" />
                <UiStatus v-else kind="hand" label="Manual" />
              </span>
              <span v-if="x.auto && x.st === 'idle'" class="ui-run-a">
                <UiButton kind="sec" sm icon="dl" label="Download" title="Download this mod now" @click="emit('get', x.id)" />
              </span>
              <span v-else-if="!x.auto && x.st !== 'done'" class="ui-run-a">
                <UiButton
                  kind="sec" sm icon="ext" :label="x.st === 'waiting' ? 'Open again' : 'Open page'"
                  title="Ctrl click or middle click opens it behind, so you stay here"
                  @click="open(x.id, $event)" @auxclick="open(x.id, $event)" @mousedown.middle.prevent
                />
                <UiButton kind="ghost" sm icon="folder" title="Choose the file yourself" @click="emit('choose', x.id)" />
              </span>
            </span>
          </template>
        </UiRow>
      </UiRows>
      </PlaceScope>
    </div>
  </div>
</template>

<style>
.ui-run {
  display: grid;
  gap: var(--ui-gap-m);

  /* a run's mod list scrolls by itself; rows boxed like every row in a card */
  .ui-run-list {
    max-height: 190px;
    overflow: auto;

    /* the scrollbar shows only under the pointer or with the keyboard in the list: the list also scrolls by itself */
    scrollbar-width: thin;
    scrollbar-color: transparent transparent;

    &:hover,
    &:focus-visible {
      scrollbar-color: var(--line) transparent;
    }

    /* alone in a Setup card, and under a folder field there */
    &.ui-fit-tall {
      max-height: 268px;
    }

    &.ui-fit-mid {
      max-height: 192px;
    }
  }

  /* every row of a run ends in the same three columns: bar, state, buttons */
  .ui-run-cols {
    display: grid;
    grid-template-columns: 56px 132px 140px;
    column-gap: var(--ui-gap-m);
    align-items: center;
    width: 100%;
  }

  .ui-run-s {
    min-width: 0;
    white-space: nowrap;
  }

  .ui-run-a {
    display: flex;
    align-items: center;
    justify-content: flex-end;
    gap: var(--ui-gap-s);
  }
}
</style>
