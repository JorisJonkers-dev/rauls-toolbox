<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- A log: lines with their time, level, text and a detail under them, as plain text that is selected and copied like any
     text. The caller filters the lines. search shows the search field and the "Warnings only" switch above it (v-model:q,
     v-model:only); title adds a head line, closable a close button in it (emits close). The box has a fixed height and
     scrolls inside, tall makes it high, and short caps it low so it does not push the page. -->
<script setup lang="ts">
import UiButton from './UiButton.vue'
import UiSearch from './UiSearch.vue'
import UiSwitch from './UiSwitch.vue'

export interface LogLine {
  /* tm: the time of day it was written */
  tm: string
  level: 'info' | 'warn' | 'err'
  text: string
  detail?: string | undefined
}
withDefaults(defineProps<{
  lines: LogLine[]
  label: string
  title?: string | undefined
  closable?: boolean | undefined
  search?: boolean | undefined
  short?: boolean | undefined
  tall?: boolean | undefined
  empty?: string | undefined
}>(), { empty: 'Nothing matches.' })
const emit = defineEmits<{ close: [] }>()
const q = defineModel<string | undefined>('q', { default: '' })
const only = defineModel<boolean | undefined>('only', { default: false })
const LEVEL = { info: '', warn: 'warning', err: 'error' } as const
</script>

<template>
  <div class="ui-log">
    <div v-if="title" class="ui-log-h">
      <span class="ui-log-t">{{ title }}</span>
      <UiButton v-if="closable" kind="ghost" sm icon="x" title="Close the log" @click="emit('close')" />
    </div>
    <div v-if="search" class="ui-log-bar">
      <UiSearch v-model="q" label="Search the log" ph="Search the log" />
      <span class="ui-log-only"><UiSwitch v-model="only" label="Warnings only" /><span>Warnings only</span></span>
    </div>
    <div class="ui-log-box" :class="{ 'ui-log-short': short, 'ui-log-tall': tall }" role="log" tabindex="0" :aria-label="label">
      <div v-for="(l, i) in lines" :key="i" class="ui-log-l" :class="`ui-log-${l.level}`">
        <span class="ui-log-tm">{{ l.tm }}</span><span class="ui-log-lv">{{ LEVEL[l.level] }}</span><span>{{ l.text }}</span>
        <div v-if="l.detail" class="ui-log-d">{{ l.detail }}</div>
      </div>
      <div v-if="!lines.length" class="ui-log-none">{{ empty }}</div>
    </div>
  </div>
</template>

<style>
.ui-log {
  display: flex;
  flex-direction: column;
  gap: var(--ui-gap-m);

  > .ui-log-h {
    display: flex;
    align-items: center;
    gap: var(--ui-gap-m);

    > .ui-log-t {
      flex: 1;
      color: var(--muted);
      font-weight: 600;
    }
  }

  > .ui-log-bar {
    display: flex;
    align-items: center;
    gap: var(--ui-gap-l);

    > .ui-log-only {
      display: inline-flex;
      align-items: center;
      gap: var(--ui-gap-m);
      margin-left: auto;
    }
  }

  > .ui-log-box {
    box-sizing: border-box;
    height: 320px;
    overflow: auto;
    padding: 6px 4px;
    background: var(--sunk);
    border-radius: var(--ui-r-card);
    font-size: 0.86rem;
    user-select: text;

    &.ui-log-short {
      height: auto;
      max-height: 150px;
    }

    &.ui-log-tall {
      height: 80vh;
    }

    .ui-log-l {
      padding: 3px 10px;
    }

    .ui-log-tm,
    .ui-log-lv {
      display: inline-block;
      margin-right: 10px;
      font-family: var(--mono);
      color: var(--muted);
    }

    .ui-log-lv {
      min-width: 7ch;
    }

    .ui-log-warn .ui-log-lv {
      color: var(--warn);
    }

    .ui-log-err .ui-log-lv {
      color: var(--err);
    }

    .ui-log-d {
      padding-left: 20px;
      color: var(--muted);
    }

    .ui-log-none {
      padding: 6px 10px;
      color: var(--muted);
    }
  }
}
</style>
