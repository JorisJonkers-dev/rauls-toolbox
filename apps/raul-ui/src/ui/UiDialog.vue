<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The gallery's dialog: the scrim, then the box with its title, its body (#default) and its buttons (#actions),
     right-aligned. size: '' (small: confirm, name, key), 'wide' (a list), 'xl' (the catalog). A click on the scrim and
     Escape emit close; focus moves into the dialog when it opens, stays in it with Tab, and goes back when it closes. -->
<script setup lang="ts">
import { nextTick, onBeforeUnmount, onMounted, onUpdated, ref, useId } from 'vue'
import { OPEN_DIALOGS, providePlace } from './context'
import UiButton from './UiButton.vue'

/* a dialog is its own place: the scope of whatever opened it does not reach its buttons */
defineOptions({ inheritAttrs: false })
const p = withDefaults(defineProps<{
  title: string
  size?: '' | 'wide' | 'xl' | undefined
  chip?: string | undefined
  closable?: boolean | undefined
  /* still: the dialog itself takes the focus and none of its buttons, so a key that is held down does not answer it */
  still?: boolean | undefined
}>(), { size: '' })
const emit = defineEmits<{ close: [] }>()
providePlace('dialog')
const id = useId()
const box = ref<HTMLElement | null>(null)
/* A dialog that a page opens is not inside the page: that moves in when it opens, and would move the dialog along. */
const host = document.getElementById('win')?.offsetWidth
  ? '#win'
  : 'body'
const me = { id, back: document.activeElement }
function key(ev: KeyboardEvent): void {
  if (OPEN_DIALOGS.at(-1) !== me) return
  if (ev.key === 'Escape') {
    /* an open menu (the list of a select) takes the key and closes alone */
    if (document.querySelector('.ui-menu')) return
    ev.stopPropagation()
    emit('close')
  } else if (ev.key === 'Tab') {
    turn(ev)
  }
}
/* Tab on the last control goes to the first, and back */
function turn(ev: KeyboardEvent): void {
  const now = document.activeElement
  /* a menu over the dialog, or another dialog, does this itself */
  if (now !== document.body && !box.value?.contains(now)) return
  const all = [
    ...box.value?.querySelectorAll<HTMLElement>('button, input, select, textarea, a[href], [tabindex]') ?? [],
  ].filter((el) => el.tabIndex >= 0 && !el.matches(':disabled') && el.checkVisibility())
  const [first, last] = [
    all[0],
    all.at(-1),
  ]
  const from = now === box.value || now === document.body
  if (ev.shiftKey
    ? from || now === first
    : now === document.body || now === last) {
    ev.preventDefault()
    ;(ev.shiftKey
      ? last
      : first)?.focus()
  }
}
onMounted(() => {
  OPEN_DIALOGS.push(me)
  document.addEventListener('keydown', key, true)
  /* first match in this order: the chosen row, a field, the main action, then the dialog itself */
  nextTick(() => {
    const el = p.still
      ? null
      : ['[aria-checked=true]', 'input', '.ui-btn-primary:not(:disabled)'].map((q) => box.value?.querySelector<HTMLElement>(q)).find(Boolean)
    ;(el ?? box.value)?.focus()
  })
})
/* the button that had the focus may be gone in the next step of the dialog */
onUpdated(() => {
  if (document.activeElement === document.body) box.value?.focus()
})
onBeforeUnmount(() => {
  OPEN_DIALOGS.splice(OPEN_DIALOGS.indexOf(me), 1)
  document.removeEventListener('keydown', key, true)
  const top = OPEN_DIALOGS.at(-1)
  /* the next dialog was opened from this one: it keeps the focus, and gives it back to where this one would */
  if (top?.back && box.value?.contains(top.back)) top.back = me.back
  else if (me.back instanceof HTMLElement) me.back.focus()
})
</script>

<template>
  <Teleport :to="host">
    <div class="ui-scrim" v-bind="$attrs" @click.self="emit('close')">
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
  </Teleport>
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
