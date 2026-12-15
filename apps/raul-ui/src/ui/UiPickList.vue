<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- THE pick list: choose one of a few places or things in a dialog (a folder, a drive, a file). Each option is one
     whole clickable row: icon, its name with a line under it (a path is middle-cut, so drive and folder name stay),
     a value on the right, and a check when chosen. Arrow keys move, Enter or a double click confirms (emit choose).
     No lines between rows; the chosen row is tinted with the accent. -->
<script setup lang="ts">
import { onMounted, ref, watch } from 'vue'
import UiIcon from './UiIcon.vue'
import UiPath from './UiPath.vue'

export interface PickItem {
  id: string
  icon: string
  title: string
  sub?: string | undefined
  path?: boolean | undefined
  meta?: string | undefined
  dis?: boolean | undefined
}
const p = defineProps<{ items: PickItem[]; label: string; scroll?: boolean | undefined }>()
const emit = defineEmits<{ choose: [id: string] }>()
const sel = defineModel<string | null>({ default: null })
const box = ref<HTMLElement | null>(null)
/* when the chosen row changes while focus is in the list (it opens with the current one chosen), focus follows it */
watch(sel, (id) => {
  if (!box.value?.contains(document.activeElement) || id === null) return
  setTimeout(() => box.value?.querySelector<HTMLElement>(`[data-id="${CSS.escape(id)}"]`)?.focus())
})
onMounted(() => {
  setTimeout(() => {
    if (sel.value !== null && box.value?.contains(document.activeElement))
      box.value.querySelector<HTMLElement>(`[data-id="${CSS.escape(sel.value)}"]`)?.focus()
  }, 50)
})
function move(d: number): void {
  const live = p.items.filter((i) => !i.dis)
  const at = live.findIndex((i) => i.id === sel.value)
  const next = live[Math.max(0, Math.min(live.length - 1, at + d))]
  if (!next) return
  sel.value = next.id
  box.value?.querySelector<HTMLElement>(`[data-id="${CSS.escape(next.id)}"]`)?.focus()
}
</script>

<template>
  <div ref="box" class="ui-pick" :class="{ 'ui-pick-scroll': scroll }" role="radiogroup" :aria-label="label" @keydown.down.prevent="move(1)" @keydown.up.prevent="move(-1)">
    <button
      v-for="it in items" :key="it.id" type="button" class="ui-pick-row" role="radio" :aria-checked="sel === it.id"
      :data-id="it.id" :disabled="it.dis" :tabindex="sel === it.id || (!sel && it === items[0]) ? 0 : -1"
      @click="sel = it.id" @dblclick="emit('choose', it.id)" @keydown.enter.prevent="sel = it.id; emit('choose', it.id)"
    >
      <span class="ui-pick-i"><UiIcon :name="it.icon" /></span>
      <span class="ui-pick-t">
        <b>{{ it.title }}</b>
        <span v-if="it.sub" class="ui-pick-s"><UiPath v-if="it.path" :path="it.sub" /><template v-else>{{ it.sub }}</template></span>
      </span>
      <span class="ui-pick-m">{{ it.meta }}</span>
      <span class="ui-pick-c"><UiIcon v-if="sel === it.id" name="check" :size="16" /></span>
    </button>
  </div>
</template>

<style>
/* the pick list: whole rows, one grid, no dividers; the chosen row tinted with the accent */
.ui-pick {
  display: grid;
  gap: var(--ui-gap-s);

  .ui-pick-row {
    display: grid;
    grid-template-columns: 24px minmax(0, 1fr) auto 20px;
    align-items: center;
    gap: var(--ui-gap-l);
    width: 100%;
    min-height: var(--ui-row-h);
    padding: var(--ui-gap-m) var(--ui-gap-l);
    border-radius: var(--ui-r-row);
    border: 1px solid transparent;
    background: none;
    color: var(--text);
    text-align: left;
    cursor: pointer;

    &:hover {
      background: var(--hover);
    }

    &:focus-visible {
      outline: 2px solid var(--accent);
      outline-offset: 1px;
    }

    &[aria-checked="true"] {
      background: var(--ui-tint);
      border-color: var(--ui-tint-line);

      .ui-pick-i {
        color: var(--accent);
      }
    }

    &:disabled {
      opacity: 0.5;
      cursor: default;
    }
  }

  .ui-pick-i {
    display: flex;
    justify-content: center;
    color: var(--muted);
  }

  .ui-pick-c {
    color: var(--accent);
  }

  .ui-pick-t {
    display: grid;
    gap: 2px;
    min-width: 0;

    b {
      font-weight: 600;
    }
  }

  .ui-pick-s {
    color: var(--muted);
    font-size: 0.86rem;
    min-width: 0;
    overflow: hidden;
  }

  .ui-pick-m {
    color: var(--muted);
    font-size: 0.86rem;
    white-space: nowrap;
    font-variant-numeric: tabular-nums;
  }
}

/* scroll: a long list stops growing and scrolls */
.ui-pick.ui-pick-scroll {
  max-height: 300px;
  overflow: auto;
}
</style>
