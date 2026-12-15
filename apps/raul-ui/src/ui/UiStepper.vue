<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The stepper: a check for a finished step, the number otherwise, the name under each, the current one in bold. Used for
     Setup's steps and for the stages inside one step. A finished step is a button back to it (emits go with its index);
     steps after the current one are not, unless reach says they may be opened. A step passed without work shows a dash
     (skipped). The stepper shows where you are, not how far the work is: no counts in it. -->
<script setup lang="ts">
import { inject } from 'vue'
import { PLACE, toValue } from './context'
import UiIcon from './UiIcon.vue'

const p = withDefaults(defineProps<{
  steps: string[]
  cur: number
  label?: string | undefined
  skipped?: number[] | undefined
  /* reach: the last step that may be opened; without it only the steps before the current one */
  reach?: number | undefined
  /* notes: a muted line under each step name; bad: the steps drawn red (a step that cannot go on) */
  notes?: string[] | undefined
  bad?: number[] | undefined
}>(), {
  skipped: () => [],
})
const emit = defineEmits<{ go: [i: number] }>()
const where = inject(PLACE, undefined)
const can = (i: number): boolean => i !== p.cur && i <= Math.max(p.cur - 1, p.reach ?? -1)
function look(i: number): 'cur' | 'skipped' | 'done' | 'todo' {
  if (i === p.cur) return 'cur'
  if (p.skipped.includes(i)) return 'skipped'
  return i < p.cur
    ? 'done'
    : 'todo'
}
</script>

<template>
  <div class="ui-stp" :class="toValue(where) && `ui-stp-in-${toValue(where)}`" :aria-label="label ?? 'Setup steps'">
    <div
      v-for="(t, i) in steps" :key="i" class="ui-stp-s" :class="[`ui-stp-${look(i)}`, { 'ui-stp-on': i < cur, 'ui-stp-bad': bad?.includes(i) }]"
      :aria-current="i === cur ? 'step' : undefined"
    >
      <component
        :is="can(i) ? 'button' : 'span'" class="ui-stp-go" :type="can(i) ? 'button' : undefined"
        :title="can(i) ? `Go to ${t}` : t" @click="can(i) && emit('go', i)"
      >
        <span class="ui-stp-n">
          <UiIcon v-if="look(i) === 'done'" name="check" :size="14" />
          <UiIcon v-else-if="look(i) === 'skipped'" name="off" :size="14" />
          <template v-else>{{ i + 1 }}</template>
        </span>
        <span class="ui-stp-lb">{{ t }}<span v-if="notes?.[i]" class="ui-stp-note">{{ notes[i] }}</span></span>
      </component>
    </div>
  </div>
</template>

<style>
/* the stepper: a line of steps, each a circle on a rail and a name under it */
.ui-stp {
  display: flex;
  align-items: flex-start;
  gap: 0;
  width: 100%;
  margin-bottom: 14px;
  padding: 14px 18px;
  box-sizing: border-box;
  border-radius: var(--ui-r-block);
  background: var(--raise);

  /* at the top of a Setup screen */
  &.ui-stp-in-setup {
    margin-bottom: var(--ui-gap-l);
  }

  /* at the top of a card of its own, one size smaller */
  &.ui-stp-in-panel {
    margin: 0;
    padding: 0 0 var(--ui-gap-l);
    border-bottom: 1px solid var(--line);
    border-radius: 0;
    background: none;
  }
}

:root[data-hc="1"] .ui-stp {
  border: 1px solid var(--line);
}

.ui-stp-s {
  position: relative;
  display: flex;
  flex: 1 1 0;
  flex-direction: column;
  align-items: center;
  gap: 6px;
  min-width: 0;

  /* the rail to the next step */
  &::after {
    content: "";
    position: absolute;
    top: 13px;
    left: 50%;
    width: 100%;
    height: 4px;
    border-radius: var(--ui-r-rail);
    background: var(--raise2);
  }

  &.ui-stp-on::after {
    background: var(--accent);
  }

  &:last-child::after {
    display: none;
  }

  .ui-stp-in-panel > &::after {
    top: 10px;
  }
}

/* a step that can be opened is a button */
.ui-stp-go {
  position: relative;
  z-index: 1;
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 6px;
  max-width: 100%;
  padding: 0;
  border: 0;
  background: none;
  color: inherit;
  font: inherit;
}

button.ui-stp-go {
  cursor: pointer;

  &:hover {
    .ui-stp-n {
      filter: brightness(1.12);
      box-shadow: 0 0 0 3px color-mix(in srgb, var(--accent) 25%, transparent);
    }

    .ui-stp-lb {
      color: var(--text);
    }
  }

  &:focus-visible {
    outline: none;

    .ui-stp-n {
      outline: 2px solid var(--accent);
      outline-offset: 2px;
    }
  }
}

.ui-stp-n {
  position: relative;
  z-index: 1;
  display: inline-flex;
  flex: none;
  align-items: center;
  justify-content: center;
  width: 28px;
  height: 28px;
  border-radius: 50%;
  background: var(--raise2);
  color: var(--muted);
  font-size: 0.85rem;
  font-weight: 700;

  .ui-stp-in-panel & {
    width: 24px;
    height: 24px;
    font-size: 0.8rem;
  }

  .ui-stp-done > .ui-stp-go > & {
    background: var(--accent);
    color: var(--on-accent);
  }

  .ui-stp-cur > .ui-stp-go > & {
    border: 2px solid var(--accent);
    background: var(--raise);
    color: var(--accent);
  }

  .ui-stp-bad > .ui-stp-go > & {
    background: var(--err);
    color: var(--on-accent);
  }

  .ui-stp-skipped > .ui-stp-go > & {
    background: var(--raise2);
    color: var(--muted);
  }
}

.ui-stp-lb {
  display: flex;
  flex-direction: column;
  max-width: 100%;
  overflow: hidden;
  color: var(--muted);
  font-size: 0.8rem;
  line-height: 1.2;
  text-align: center;
  text-overflow: ellipsis;
  white-space: nowrap;

  .ui-stp-cur > .ui-stp-go > & {
    color: var(--text);
    font-weight: 700;
  }
}

.ui-stp-note {
  display: block;
  color: var(--muted);
  font-size: 0.82rem;
  font-weight: 400;
}
</style>
