<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The gallery's dialog: the scrim, then the box with its title, its body (#default) and its buttons (#actions),
     right-aligned. size: '' (small: confirm, name, key), 'wide' (a list), 'xl' (the catalog). A click on the scrim and
     Escape emit close; focus moves into the dialog when it opens and back when it closes. -->
<script setup lang="ts">
import { nextTick, onBeforeUnmount, onMounted, ref, useId } from 'vue'
import { providePlace } from './context'
import UiButton from './UiButton.vue'

withDefaults(defineProps<{ title: string; size?: '' | 'wide' | 'xl' | undefined; chip?: string | undefined; closable?: boolean | undefined }>(), { size: '' })
const emit = defineEmits<{ close: [] }>()
/* a dialog is its own place: the scope of whatever opened it does not reach its buttons */
providePlace('dialog')
const id = useId()
const box = ref<HTMLElement | null>(null)
const back = document.activeElement
function key(ev: KeyboardEvent): void {
  if (ev.key === 'Escape') {
    /* an open menu (the list of a select) takes the key and closes alone */
    if (document.querySelector('.ui-menu')) return
    ev.stopPropagation()
    emit('close')
  }
}
onMounted(() => {
  document.addEventListener('keydown', key, true)
  /* first match in this order: the chosen row, a field, the main action, then the dialog itself */
  nextTick(() => {
    const el = ['[aria-checked=true]', 'input', '.ui-btn-primary:not(:disabled)'].map((q) => box.value?.querySelector<HTMLElement>(q)).find(Boolean)
    ;(el ?? box.value)?.focus()
  })
})
onBeforeUnmount(() => {
  document.removeEventListener('keydown', key, true)
  if (back instanceof HTMLElement) back.focus()
})
</script>

<template>
  <div class="ui-scrim" @click.self="emit('close')">
    <div
      ref="box" class="dlg ui-dlg" :class="{ 'ui-wide': size === 'wide' || size === 'xl', 'ui-xl': size === 'xl' }" role="dialog"
      aria-modal="true" :aria-labelledby="id" tabindex="-1"
    >
      <div v-if="chip || closable" class="ui-dlgh">
        <h2 :id="id">{{ title }}</h2><span v-if="chip" class="ui-dlgh-chip">{{ chip }}</span><span class="ui-dlgh-sp" />
        <UiButton v-if="closable" kind="ghost" icon="x" title="Close, resume later" @click="emit('close')" />
      </div>
      <h2 v-else :id="id">{{ title }}</h2>
      <slot />
      <div v-if="$slots.actions" class="cca ui-cca"><slot name="actions" /></div>
    </div>
  </div>
</template>

<style>
/* the dialog: the scrim over the window, the box in its middle. The legacy script finds the box and its buttons by dlg and cca. */
.ui-scrim {
  position: fixed;
  inset: 0;
  z-index: 40;
  display: flex;
  align-items: center;
  justify-content: center;
  background: var(--ui-scrim);
  animation: ui-fade 0.15s;
}

.ui-dlg {
  width: 520px;
  max-width: calc(100vw - 32px);
  max-height: calc(100vh - 48px);
  padding: 20px 22px;
  overflow: auto;
  border-radius: var(--ui-r-hero);
  background: var(--raise);
  box-shadow: var(--ui-shadow-dlg);
  animation: ui-pop 0.18s ease-out;

  &.ui-wide {
    width: 760px;
  }

  &.ui-xl {
    width: 820px;
  }

  h2 {
    margin: 0 0 6px;
    font-size: 1.2rem;
  }
}

/* the buttons of a dialog, at the right */
.ui-cca {
  display: flex;
  gap: var(--ui-gap-m);
  align-items: center;
  justify-content: flex-end;
  margin-top: var(--ui-gap-l);
}

:root[data-hc="1"] .ui-dlg {
  border: 1px solid var(--line);
}

/* a title with a chip after it, and the close button at the end */
.ui-dlgh {
  display: flex;
  align-items: center;
  gap: var(--ui-gap-l);
  margin-bottom: 10px;

  h2 {
    margin: 0;
  }
}

.ui-dlgh-chip {
  display: inline-flex;
  align-items: center;
  gap: var(--btn-ig);
  height: var(--btn-hs);
  padding: 0 var(--btn-pxs);
  border-radius: var(--btn-r);
  color: var(--muted);
  white-space: nowrap;
}

.ui-dlgh-sp {
  flex: 1;
}

@keyframes ui-fade {
  from {
    opacity: 0;
  }

  to {
    opacity: 1;
  }
}

@keyframes ui-pop {
  from {
    opacity: 0;
    transform: scale(0.97);
  }

  to {
    opacity: 1;
    transform: none;
  }
}
</style>
