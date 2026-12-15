<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The gallery's status (approved B): one icon per meaning plus a label. No label: the icon alone (leading status icon),
     and the title says it. kind: ok | warn | err | fail | info | off | run | wait | lock | hand | dl | dling (downloading: the arrow moves) | ready. -->
<script setup lang="ts">
import { computed, inject } from 'vue'
import { PLACE, toValue } from './context'
import UiIcon from './UiIcon.vue'

const p = withDefaults(defineProps<{ kind?: string | undefined; label?: string | undefined; title?: string | undefined; size?: number | undefined; inline?: boolean | undefined; fixed?: boolean | undefined }>(), { kind: 'off', label: '', size: 16 })
const ST: Record<string, [string, string]> = {
  ok: ['ok', 'ok'],
  warn: ['warn', 'warn'],
  fail: ['err', 'err'],
  err: ['err', 'err'],
  info: ['info', 'info'],
  off: ['off', 'off'],
  run: ['refresh', 'acc'],
  wait: ['off', 'off'],
  lock: ['lock', 'off'],
  hand: ['hand', 'warn'],
  dl: ['dl', 'off'],
  dling: ['dl', 'acc'],
  ready: ['box', 'acc'],
}
/* in the action slot of a catalog card the status fills the slot, as high as a button */
const where = toValue(inject(PLACE, undefined))
const look = computed((): [string, string] => ST[p.kind] ?? ['off', 'off'])
</script>

<template>
  <span
    class="ui-stt" :class="[`ui-stt-${look[1]}`, { 'ui-stt-iconly': !label, 'ui-stt-inline': inline, 'ui-stt-fixed': fixed, 'ui-stt-in-catcard': where === 'catcard' }]" :role="label ? undefined : 'img'"
    :aria-label="label ? undefined : (title || kind)" :title="title"
  >
    <UiIcon :name="look[0]" :size="size" :cls="kind === 'run' ? 'spin' : kind === 'dling' ? 'ui-dlmove' : ''" /><span v-if="label">{{ label }}</span>
  </span>
</template>

<style>
.ui-stt {
  display: inline-flex;
  align-items: center;
  gap: var(--btn-ig);
  font-weight: 600;
  line-height: 1;
  white-space: nowrap;

  > svg {
    flex: none;
    display: block;
  }

  > span {
    display: block;
    line-height: 1;
  }

  /* after a label in a line of text */
  &.ui-stt-inline {
    margin-left: 6px;
    vertical-align: middle;
  }

  /* in a header line it keeps its size */
  &.ui-stt-fixed {
    flex: none;
  }

  &.ui-stt-in-catcard {
    box-sizing: border-box;
    justify-content: center;
    width: 100%;
    height: var(--h);
    padding: 0 var(--ui-gap-s);
  }

  &.ui-stt-ok {
    color: var(--ok);
  }

  &.ui-stt-warn {
    color: var(--warn);
  }

  &.ui-stt-err {
    color: var(--err);
  }

  &.ui-stt-acc {
    color: var(--accent);
  }

  /* info is neutral, not blue */
  &.ui-stt-info,
  &.ui-stt-off {
    color: var(--muted);
  }
}

/* downloading: the arrow drops and comes back, like a file coming in */
.ui-dlmove {
  animation: ui-dlmove 1s ease-in-out infinite;
}

@keyframes ui-dlmove {
  0% {
    transform: translateY(-3px);
    opacity: 0.35;
  }

  45% {
    transform: none;
    opacity: 1;
  }

  100% {
    transform: translateY(2px);
    opacity: 0.35;
  }
}

@media (prefers-reduced-motion: reduce) {
  .ui-dlmove {
    animation: none;
  }
}
</style>
