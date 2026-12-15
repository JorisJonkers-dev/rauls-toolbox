<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The gallery's toast: an icon, the text, its actions (#actions) and the dismiss button, which emits close. bad: the
     error look; snack: the larger note with its own actions (Not tested yet); job: a running job (its name in label), with
     the button to its page in #actions and no dismiss button. Toasts stack in UiToasts at the bottom of the window.
     tid: the toast's identity; the demo pauses the timer of the toast under the pointer by it. -->
<script setup lang="ts">
import { providePlace } from './context'
import UiButton from './UiButton.vue'
import UiIcon from './UiIcon.vue'

withDefaults(defineProps<{
  text: string
  icon?: string | undefined
  bad?: boolean | undefined
  snack?: boolean | undefined
  job?: boolean | undefined
  label?: string | undefined
  tid?: string | undefined
}>(), { icon: 'info' })

const emit = defineEmits<{ close: [] }>()

providePlace('toast')
</script>

<template>
  <div
    class="toast ui-toast" :class="{ 'ui-snack': snack, 'ui-job': job }" :role="job ? 'group' : snack ? 'note' : 'status'"
    :aria-live="job ? 'off' : undefined" :aria-label="job ? `Running: ${label ?? text}` : undefined" :data-key="tid"
  >
    <span class="ui-ti" :class="{ 'ui-bad': bad }"><UiIcon :name="bad ? 'err' : icon" :size="16" /></span>
    <span class="ui-tt">{{ text }}</span>
    <div v-if="snack && $slots.actions" class="ui-ta"><slot name="actions" /></div>
    <slot v-else name="actions" />
    <UiButton v-if="!job" kind="ghost" icon="x" title="Dismiss" @click="emit('close')" />
  </div>
</template>

<style>
/* the toast: an icon, the text, its buttons; the demo finds it by toast and its data-key */
.ui-toast {
  display: flex;
  align-items: center;
  gap: 10px;
  width: 100%;
  min-height: 52px;
  padding: var(--ui-gap-m) var(--ui-gap-m) var(--ui-gap-m) var(--ui-gap-l);
  border-radius: var(--ui-r-toast);
  background: var(--sel);
  box-shadow: var(--ui-shadow-toast);
  animation: ui-pop 0.18s ease-out;

  > .ui-tt {
    flex: 1;
    min-width: 0;
  }

  > .ui-ti {
    display: inline-flex;
    flex: none;
    align-items: center;
    justify-content: center;
    width: 28px;
    height: 28px;
    border-radius: 50%;
    background: var(--raise2);
    color: var(--muted);

    &.ui-bad {
      color: var(--err);
    }
  }

  /* a running job: the name is one line, its icon in the accent */
  &.ui-job {
    > .ui-ti {
      color: var(--accent);
    }

    > .ui-tt {
      overflow: hidden;
      text-overflow: ellipsis;
      white-space: nowrap;
    }
  }

  /* the larger note with its own actions */
  &.ui-snack {
    flex-wrap: wrap;

    > .ui-ti {
      color: var(--warn);
    }

    > .ui-tt {
      flex: 1;
      min-width: 0;
      font-weight: 650;
      white-space: nowrap;
    }

    > .ui-ta {
      display: flex;
      flex-wrap: wrap;
      gap: var(--ui-gap-m);
      justify-content: flex-end;
    }
  }
}
</style>
