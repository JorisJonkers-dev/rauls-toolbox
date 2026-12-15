<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The gallery's button (Buttons). kind: primary | sec | ghost; danger is the one delete button; sm is the compact 28px;
     no label draws the icon button (give a title); busy swaps the icon for the spinner and adds the dots;
     the default slot holds custom content (a key cap) in place of a label. -->
<script setup lang="ts">
import type { Verb } from './actions'
import type { Place } from './context'
import { computed, inject } from 'vue'
import { ACTIONS } from './actions'
import { PLACE, toValue } from './context'
import UiIcon from './UiIcon.vue'

const p = withDefaults(defineProps<{
  verb?: Verb | undefined
  label?: string | undefined
  kind?: 'primary' | 'sec' | 'ghost' | undefined
  icon?: string | undefined
  act?: string | undefined
  arg?: string | number | undefined
  k?: string | undefined
  dis?: boolean | undefined
  sm?: boolean | undefined
  lg?: boolean | undefined
  danger?: boolean | undefined
  title?: string | undefined
  pop?: 'menu' | 'listbox' | 'dialog' | undefined
  exp?: boolean | undefined
  busy?: boolean | undefined
  /* trail: an icon after the text, as the chevron on Next */
  trail?: string | undefined
  /* nudge: an accent ring that pulses three times, on the control that unblocks a step */
  nudge?: boolean | undefined
  /* pressed: a toggle button that is on (Show advanced settings): the selected look and aria-pressed */
  pressed?: boolean | undefined
  /* place: where the button sits, when the parent cannot provide it (the history buttons of the top bar) */
  place?: Place | undefined
}>(), { kind: 'sec', arg: '' })
const inherited = inject(PLACE, undefined)
const where = computed(() => p.place ?? toValue(inherited))
/* the legacy script finds the buttons of a dialog by .btn, .primary and .danger: those stay on them as bare hooks */
const hook = computed(() => where.value === 'dialog')
/* a verb gives the icon, the label and the busy label */
const ico = computed(() => p.icon ?? (p.verb ? ACTIONS[p.verb][0] : undefined))
const text = computed(() => p.verb
  ? (p.busy
      ? ACTIONS[p.verb][2]
      : p.label ?? ACTIONS[p.verb][1])
  : p.label)
</script>

<template>
  <button
    type="button" class="ui-btn" :data-act="act" :data-arg="arg"
    :class="[`ui-btn-${kind}`, { 'btn': hook, 'primary': hook && kind === 'primary', 'danger': hook && danger, 'ui-btn-sm': sm, 'ui-btn-lg': lg, 'ui-btn-danger': danger, 'ui-btn-icon': !text, 'ui-btn-busy': busy, 'ui-nudge': nudge, 'ui-on': pressed, [`ui-btn-in-${where}`]: !!where }]"
    :data-k="k || (act ? `${act}:${arg}` : undefined)" :disabled="dis || busy" :title="title"
    :aria-label="text ? undefined : title" :aria-pressed="pressed" :aria-haspopup="pop"
    :aria-expanded="pop ? exp : undefined"
  >
    <UiIcon v-if="ico" :name="busy ? 'refresh' : ico" />
    <slot />
    <span v-if="text">{{ busy ? text.replace(/[….]+$/, '') : text }}<span v-if="busy" class="ui-btn-dots" aria-hidden="true" /></span>
    <UiIcon v-if="trail && !busy" :name="trail" />
  </button>
</template>

<style>
.ui-btn {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: var(--btn-ig);
  box-sizing: border-box;
  height: var(--btn-h);
  padding: 0 var(--btn-px);
  border-radius: var(--ui-r-row);
  /* a surface that lights up under the pointer (a row) lifts its buttons with it through these two, so a button never
     melts into the surface */
  background: var(--ui-btn-bg, var(--raise2));
  color: var(--text);
  font-size: 13px;
  font-weight: 600;
  line-height: 1;
  white-space: nowrap;
  transition: background 0.15s, transform 0.1s;

  &:hover:not(:disabled) {
    background: var(--ui-btn-bg-hover, var(--hover));
  }

  &:active:not(:disabled) {
    transform: translateY(1px);
  }

  &:disabled {
    cursor: not-allowed;
  }

  &[aria-expanded="true"] {
    background: var(--hover);
  }

  > svg {
    flex: none;
    display: block;
  }

  > span {
    display: block;
    line-height: 1;
  }

  &.ui-btn-primary {
    background: var(--accent);
    color: var(--on-accent);
    box-shadow: var(--ui-shadow-press);

    &:hover:not(:disabled) {
      background: var(--ui-accent-hover);
    }
  }

  &.ui-btn-ghost {
    background: transparent;
    color: var(--muted);

    &:hover:not(:disabled) {
      color: var(--text);
      background: var(--raise2);
    }
  }

  &.ui-btn-danger {
    color: var(--err);
    background: var(--raise2);

    &:hover:not(:disabled) {
      background: color-mix(in srgb, var(--err) 18%, var(--raise2));
    }
  }

  &.ui-btn-sm {
    height: var(--btn-hs);
    padding: 0 var(--btn-pxs);
  }

  &.ui-btn-icon {
    width: var(--btn-h);
    height: var(--btn-h);
    padding: 0;

    &.ui-btn-sm {
      width: var(--btn-hs);
      height: var(--btn-hs);
    }
  }

  &.ui-btn-busy > svg {
    animation: ui-btn-spin 1s linear infinite;
  }

  &.ui-btn-lg {
    height: 44px;
    padding: 0 34px;
    font-size: 1rem;
    min-width: 180px;
    justify-content: center;
  }

  /* in the floating action bar: tonal, flat, the primary without its edge */
  &.ui-btn-in-bar {
    flex: none;
    padding: 0 12px;
    border-radius: var(--btn-r);
    box-shadow: none;

    &:not(.ui-btn-primary) {
      background: transparent;

      &:hover:not(:disabled) {
        background: var(--hover);
      }
    }

    &.ui-btn-sec {
      background: var(--sel);
    }

    &.ui-btn-icon {
      padding: 0;
    }
  }

  /* the action of a tab row: a quiet text button as tall as a tab */
  &.ui-btn-in-tabs {
    height: var(--hsm);
    padding: 0 var(--btn-pxs);
    border-radius: var(--btn-r);
    background: none;
    box-shadow: none;
    border: 0;
    color: var(--muted);

    &:hover:not(:disabled) {
      background: var(--hover);
      color: var(--text);
    }

    &.ui-btn-primary {
      color: var(--accent);

      &:hover:not(:disabled) {
        background: var(--hover);
        color: var(--accent);
      }
    }

    &.ui-btn-icon {
      width: var(--hsm);
      padding: 0;
    }
  }

  /* the action of a notice is as tall as a small button */
  &.ui-btn-in-notice {
    height: var(--hsm);
  }

  /* in a list row, a tonal button sits one step above the row; in an open row it sits on the open row's fill */
  &.ui-btn-in-row:not(.ui-btn-primary, .ui-btn-ghost) {
    background: var(--ui-btn-bg, var(--sel));

    &:hover {
      background: var(--hover);
    }
  }

  &.ui-btn-in-row-open:not(.ui-btn-primary, .ui-btn-ghost) {
    background: var(--raise2);
  }

  /* in a group header a ghost button has no fill, not even under the pointer */
  &.ui-btn-in-group.ui-btn-ghost {
    background: none;
    box-shadow: none;

    &:hover:not(:disabled) {
      background: none;
    }
  }

  /* the two halves of the split run button: one colour, one outer edge, a divider between them */
  &.ui-btn-in-split {
    padding: 0 12px;
    box-shadow: none;
    border-radius: var(--btn-r);
    border-top-right-radius: 0;
    border-bottom-right-radius: 0;

    &:last-child {
      border-radius: var(--btn-r);
      border-top-left-radius: 0;
      border-bottom-left-radius: 0;
      border-left: 1px solid color-mix(in srgb, var(--text) 16%, transparent);
    }

    &.ui-btn-icon {
      padding: 0;
    }
  }

  /* in a sunk card the tonal button is one step above the card */
  &.ui-btn-in-sunk:not(.ui-btn-primary, .ui-btn-ghost) {
    background: var(--sel);
  }

  /* a toast keeps the size of its buttons */
  &.ui-btn-in-toast {
    flex: none;
  }

  /* the page bar keeps its buttons their size */
  &.ui-btn-in-pbar {
    flex: none;
  }

  /* the chevrons of the chip strip keep their size */
  &.ui-btn-in-strip {
    flex: none;
  }

  /* the action of an empty picture is as wide as its words, no wider than the frame */
  &.ui-btn-in-empty {
    flex: none;
    width: max-content;
    max-width: 100%;
  }

  &.ui-btn-in-task {
    justify-content: center;
    min-width: 84px;
  }

  /* the action of a catalog card fills its slot */
  &.ui-btn-in-catcard {
    box-sizing: border-box;
    justify-content: center;
    width: 100%;
  }

  /* Next, the last button of the Setup actions, is a little larger */
  &.ui-btn-in-wiznav.ui-btn-primary:last-child {
    height: 42px;
    padding: 0 26px;
    font-size: 0.95rem;
  }

  /* back and forward in the top bar: small, quiet icons that fade when there is nowhere to go */
  &.ui-btn-in-nav {
    width: var(--hsm);
    height: var(--hsm);
    color: var(--muted);

    &:hover:not(:disabled) {
      color: var(--text);
      background: var(--hover);
    }

    &:disabled {
      opacity: 0.35;
    }
  }

  /* a primary button that cannot go on yet */
  &.ui-btn-primary.ui-btn-danger {
    background: var(--err);
    border-color: var(--err);
    color: var(--ui-on-danger);
  }

  /* a toggle button that is on */
  &.ui-on,
  &.ui-on:hover:not(:disabled) {
    background: var(--sel);
    box-shadow: none;
    color: var(--text);
  }

  /* attention: the control that unblocks a step pulses an accent ring */
  &.ui-nudge {
    outline: 2px solid var(--accent);
    outline-offset: 2px;
    animation: ui-nudge 1.2s ease-out 3;
    color: var(--text);
  }
}

:root[data-hc="1"] .ui-btn {
  border: 1px solid var(--line);
}

.ui-btn-dots {
  display: inline-block;
  width: 1.1em;
  text-align: left;

  &::after {
    content: '...';
    animation: ui-btn-dots 1.2s steps(1, end) infinite;
  }
}

@keyframes ui-btn-spin {
  to {
    transform: rotate(360deg);
  }
}

@keyframes ui-btn-pulse {
  0%,
  100% {
    opacity: 1;
  }

  50% {
    opacity: 0.35;
  }
}

@keyframes ui-btn-dots {
  0% {
    content: '.';
  }

  34% {
    content: '..';
  }

  67% {
    content: '...';
  }
}

@keyframes ui-nudge {
  0% {
    box-shadow: 0 0 0 0 color-mix(in srgb, var(--accent) 55%, transparent);
  }

  100% {
    box-shadow: 0 0 0 10px transparent;
  }
}

/* no motion: the spinner only pulses, the dots stand still, the nudge does not pulse */
@media (prefers-reduced-motion: reduce) {
  .ui-btn.ui-nudge {
    animation: none;
  }

  .ui-btn.ui-btn-busy > svg {
    animation: ui-btn-pulse 1.6s ease-in-out infinite;
  }

  .ui-btn-dots::after {
    animation: none;
    content: '…';
  }
}

:root[data-motion="0"] {
  .ui-btn.ui-btn-busy > svg {
    animation: ui-btn-pulse 1.6s ease-in-out infinite;
  }

  .ui-btn-dots::after {
    animation: none;
    content: '…';
  }
}
</style>
