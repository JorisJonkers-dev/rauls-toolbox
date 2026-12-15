<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- A strip of choices in one line (the locations of Side by side): chips as tabs with the chosen one underlined, a
     chevron at each end that scrolls the strip, and the wheel scrolls it sideways. The chosen chip is kept in view.
     items: [id, label]; v-model is the chosen id. -->
<script setup lang="ts">
import { nextTick, ref, watch } from 'vue'
import { providePlace } from './context'
import UiButton from './UiButton.vue'

const p = defineProps<{ items: [id: string, label: string][]; label: string }>()

providePlace('strip')

providePlace('strip')

const cur = defineModel<string>({ required: true })
const strip = ref<HTMLElement | null>(null)
function go(dir: number): void {
  const el = strip.value
  el?.scrollBy({ left: dir * Math.max(200, el.clientWidth * 0.7), behavior: 'smooth' })
}
function wheel(ev: WheelEvent): void {
  const el = strip.value
  if (!el || Math.abs(ev.deltaY) <= Math.abs(ev.deltaX)) return
  ev.preventDefault()
  el.scrollLeft += ev.deltaY
}
watch(() => [cur.value, p.items.length], () => nextTick(() => {
  strip.value?.querySelector('[aria-selected="true"]')?.scrollIntoView({ block: 'nearest', inline: 'nearest' })
}))
</script>

<template>
  <div class="ui-strip">
    <UiButton kind="ghost" sm icon="chev" title="Earlier items" class="ui-strip-l" @click="go(-1)" />
    <div ref="strip" class="ui-strip-items" role="tablist" :aria-label="label" @wheel="wheel">
      <button
        v-for="[id, t] in items" :key="id" type="button" role="tab" class="ui-strip-chip" :aria-selected="id === cur" :data-tour="`strip-${id}`"
        @click="cur = id"
      >
        {{ t }}
      </button>
    </div>
    <UiButton kind="ghost" sm icon="chev" title="Later items" @click="go(1)" />
  </div>
</template>

<style>
.ui-strip {
  flex: 1;
  min-width: 0;
  display: flex;
  align-items: center;
  gap: var(--ui-gap-s);

  /* the first chevron points left */
  > .ui-strip-l svg {
    transform: rotate(180deg);
  }

  > .ui-strip-items {
    flex: 1;
    min-width: 0;
    display: flex;
    gap: var(--ui-gap-m);
    overflow: auto hidden;
    scrollbar-width: thin;
    scroll-behavior: smooth;
    mask-image: linear-gradient(90deg, var(--bg) calc(100% - 28px), transparent 100%);
  }
}

.ui-strip-chip {
  flex: none;
  height: var(--h, 32px);
  padding: 0 12px;
  border: 0;
  border-bottom: 2px solid transparent;
  background: none;
  color: var(--muted);
  font: inherit;
  font-size: 13px;
  white-space: nowrap;
  cursor: pointer;

  &:hover {
    color: var(--text);
  }

  &[aria-selected="true"] {
    color: var(--text);
    border-bottom-color: var(--accent);
  }
}
</style>
