<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- THE folder: shows, finds and edits one folder, the same everywhere (Setup, Settings, System).
     The path sits in the standard field and is typed in directly (Enter or leaving the field commits it). Inside the
     field: the state icon on the left; on the right Find (looks on the drives), the folder (opens the picker) and open
     (shows it in the file manager). space: the folder's drive as one bar, used already (blue), needed here (orange), free (green), and what is
     needed, drawn as one block with the bar and "142 GB free on D:" under it. -->
<script setup lang="ts">
import { computed, inject, ref, watch } from 'vue'
import { PLACE, toValue } from './context'
import UiBar from './UiBar.vue'
import UiButton from './UiButton.vue'
import UiField from './UiField.vue'
import UiStatus from './UiStatus.vue'
import UiText from './UiText.vue'

const p = defineProps<{
  id: string
  label: string
  path: string
  state: 'ok' | 'warn' | 'err' | 'run' | 'off'
  /* fixed: the Toolbox decides this folder; it shows and opens, it is not typed in or picked */
  fixed?: boolean | undefined
  /* typed: nothing here can look for a folder or open it, so the field has only the buttons that the page puts in #extra */
  typed?: boolean | undefined
  /* divided: a line and room above, for a section after another in a card */
  divided?: boolean | undefined
  none?: string | undefined
  why?: string | undefined
  find?: boolean | undefined
  /* GB: free on the folder's drive, needed here, and the drive's size (without it the bar spans the free room) */
  space?: { free: number; need: number; total?: number | undefined } | undefined
}>()
const emit = defineEmits<{ commit: [path: string]; browse: []; find: []; open: [] }>()
/* in a card the folder has no block of its own; in a list of rows it is one row */
const where = inject(PLACE, undefined)
const draft = ref(p.path)
/* leaving the field commits what was typed once: the page may ask first, and a no must not bring the question back each time */
let sent = ''
watch(() => p.path, (v) => {
  draft.value = v
  sent = ''
})
function commit(again: boolean): void {
  const v = draft.value.trim()
  if (v === p.path || (v === sent && !again)) return
  sent = v
  emit('commit', v)
}
const drive = computed(() => /^[a-z](?=:)/i.exec(p.path)?.[0].toUpperCase() ?? (p.path.split(/[\\/]/).find(Boolean) ?? ''))
const low = computed(() => !!p.space && p.space.free < p.space.need * 1.5)
/* the drive as one bar: what is on it already, what this folder will take, what stays free */
const parts = computed(() => {
  const sp = p.space
  if (!sp) return null
  const total = Math.max(sp.total ?? sp.free, sp.free, 1)
  const need = Math.min(sp.need, sp.free)
  return {
    total,
    used: total - sp.free,
    need,
    free: sp.free - need,
    known: sp.total !== undefined,
  }
})
</script>

<template>
  <div class="ui-folder" :class="[{ 'ui-folder-low': low, 'ui-folder-divided': divided }, toValue(where) === 'panel' && 'ui-folder-bare', toValue(where) === 'grouped' && 'ui-folder-in-group']">
    <UiField
      :id="id" v-model="draft" :label="label" mono :ro="fixed" :error="state === 'err' ? why : undefined"
      :hint="state === 'err' ? undefined : !path && none ? none : why" @enter="commit(true)" @blur="commit(false)"
    >
      <template #lead><UiStatus :kind="state === 'off' ? 'wait' : state" :title="why" /></template>
      <template #trail>
        <UiButton v-if="find" kind="ghost" sm icon="search" title="Look for it on the drives" :busy="state === 'run'" @click="emit('find')" />
        <slot name="extra" />
        <UiButton v-if="!fixed && !typed" kind="ghost" sm icon="folder" title="Browse for the folder" @click="emit('browse')" />
        <UiButton v-if="!typed" kind="ghost" sm icon="ext" title="Open the folder in the file manager" :dis="!path || state === 'err'" @click="emit('open')" />
      </template>
    </UiField>
    <slot />
    <div v-if="space && parts && path && (state === 'ok' || state === 'warn')" class="ui-folder-space">
      <UiBar
        :segs="[['ready', parts.used, 'Used already'], ['hitch', parts.need, 'Needed here'], ['ok', parts.free, 'Free']]"
        :total="parts.total"
      />
      <span class="ui-folder-info">
        <span v-if="parts.known" class="ui-folder-key ui-folder-used">{{ parts.used }} GB used</span>
        <span class="ui-folder-key ui-folder-need">about {{ space.need }} GB needed</span>
        <span class="ui-folder-key ui-folder-free" :class="{ 'ui-folder-low': low }">{{ space.free }} GB free</span>
        <UiText>{{ parts.known ? `of ${parts.total} GB on ${drive}` : `on ${drive}` }}</UiText>
      </span>
    </div>
  </div>
</template>

<style>
/* the folder block: one shared background for the field, its buttons and the space under it */
.ui-folder {
  display: grid;
  gap: var(--ui-gap-l);
  padding: var(--ui-pad-card);
  border-radius: var(--ui-r-card);
  background: var(--raise);

  /* the space block is also drawn by UiFindBar */
  .ui-folder-space {
    display: grid;
    gap: 6px;
  }

  .ui-folder-info {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 14px;
    font-size: 0.88rem;
  }

  /* the key of the bar: a dot in the part's colour, then its amount */
  .ui-folder-key {
    display: inline-flex;
    align-items: center;
    gap: 6px;

    &::before {
      content: '';
      width: 8px;
      height: 8px;
      border-radius: 50%;
      background: var(--ok);
    }

    &.ui-folder-used::before {
      background: var(--accent);
    }

    &.ui-folder-need::before {
      background: var(--warn);
    }

    &.ui-folder-low {
      color: var(--warn);
    }
  }
}

/* in a list of rows the folder is one row, with no block of its own */
.ui-folder.ui-folder-in-group {
  background: none;
  border-radius: 0;
  padding: 10px var(--ui-pad-card);
}

/* in a card the folder is a field of the card */
.ui-folder.ui-folder-bare {
  background: none;
  border-radius: 0;
  padding: 0;

  &.ui-folder-divided {
    margin-top: var(--ui-gap-s);
    padding-top: var(--ui-pad-card);
    border-top: 1px solid var(--line);
  }
}
</style>
