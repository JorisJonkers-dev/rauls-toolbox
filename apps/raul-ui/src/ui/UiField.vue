<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The gallery's text field: the label sits inside, where a placeholder would be while empty, and moves small to the top
     once focused or filled. One line of hint or error under it. icon on the left; #trail holds trailing buttons.
     v-model holds the text; Enter emits enter; reveal adds the eye that shows a password. -->
<script setup lang="ts">
import { inject, ref } from 'vue'
import { PLACE, toValue } from './context'
import UiButton from './UiButton.vue'
import UiIcon from './UiIcon.vue'

withDefaults(defineProps<{
  id: string
  label: string
  type?: string | undefined
  hint?: string | undefined
  error?: string | undefined
  icon?: string | undefined
  dis?: boolean | undefined
  ro?: boolean | undefined
  mono?: boolean | undefined
  reveal?: boolean | undefined
  /* compact: 36px high, in a row; the label shows as the placeholder */
  compact?: boolean | undefined
  /* narrow: a compact short field for a number (120px wide), with unit as a muted word after it; min and step are those of a number field */
  narrow?: boolean | undefined
  unit?: string | undefined
  min?: number | undefined
  /* k: the focus key a page can ask to focus after it renders (data-k) */
  k?: string | undefined
  step?: number | undefined
  /* max: the most characters */
  max?: number | undefined
}>(), { type: 'text' })
const emit = defineEmits<{ enter: []; blur: [] }>()
const value = defineModel<string | undefined>({ default: '' })
const shown = ref(false)
/* in the actions of a list row the field takes the room that is left */
const where = inject(PLACE, undefined)
/* the text as typed, always a string: a number field does not turn it into a number */
function typed(ev: Event): void {
  if (ev.target instanceof HTMLInputElement) value.value = ev.target.value
}
</script>

<template>
  <div class="ui-fldw" :class="{ 'ui-compact': compact || narrow, 'ui-narrow': narrow, 'ui-fldw-in-row': ['row', 'row-open'].includes(toValue(where) ?? '') }">
    <div class="ui-fld" :class="{ 'ui-bad': !!error, 'ui-dis': dis }">
      <span v-if="icon || $slots.lead" class="ui-fld-i"><slot name="lead"><UiIcon v-if="icon" :name="icon" /></slot></span>
      <div class="ui-fld-b">
        <input
          :id="id" :value="value" class="ui-fld-in" :class="{ 'ui-fld-mono': mono }" :type="type === 'password' && shown ? 'text' : type"
          :placeholder="compact || narrow ? label : ' '" autocomplete="off"
          spellcheck="false" :disabled="dis" :readonly="ro" :min="min" :step="step" :maxlength="max" :data-k="k" :aria-invalid="error ? true : undefined"
          :aria-describedby="hint || error ? `${id}-h` : undefined" @input="typed" @keydown.enter="emit('enter')"
          @blur="emit('blur')"
        >
        <label :for="id">{{ label }}</label>
      </div>
      <span v-if="$slots.trail || reveal || unit" class="ui-fld-t">
        <span v-if="unit" class="ui-unit">{{ unit }}</span>
        <slot name="trail" />
        <UiButton v-if="reveal" kind="ghost" sm icon="eye" title="Show or hide the key" @click="shown = !shown" />
      </span>
    </div>
    <div v-if="hint || error" :id="`${id}-h`" class="ui-fld-h" :class="{ 'ui-err': !!error }" :role="error ? 'alert' : undefined">{{ error || hint }}</div>
  </div>
</template>

<style>
/* the field: the label sits inside, where a placeholder would be while empty, and moves small to the top once focused or filled */
.ui-fldw {
  display: flex;
  flex-direction: column;
  gap: var(--ui-gap-s);
  width: 100%;
  min-width: 0;
  margin-bottom: var(--ui-gap-l);

  /* a field in the actions column of a row takes the room that is left */
  &.ui-fldw-in-row {
    flex: 1;
    min-width: 0;
    margin: 0;
  }

  /* a short number field: the label is the placeholder, the unit follows the digits */
  &.ui-narrow {
    width: 120px;
  }
}

.ui-fld {
  position: relative;
  display: flex;
  align-items: center;
  gap: var(--ui-gap-m);
  height: 52px;
  padding: 0 var(--ui-gap-m) 0 var(--ui-pad-card);
  border: 1px solid var(--line);
  border-radius: var(--ui-r-row);
  background: var(--raise2);
  transition: border-color 0.12s;

  &:focus-within {
    border-color: var(--accent);
  }

  &.ui-bad {
    border-color: var(--err);
  }

  &.ui-dis {
    opacity: 0.55;
  }
}

.ui-fld-i {
  display: inline-flex;
  flex: none;
  color: var(--muted);
}

.ui-fld-b {
  position: relative;
  flex: 1;
  min-width: 0;
  height: 100%;
}

.ui-fld-in {
  position: absolute;
  inset: 0;
  width: 100%;
  min-width: 0;
  height: 100%;
  padding: 20px 0 4px;
  border: 0;
  outline: 0;
  background: none;
  color: var(--text);
  font-size: 0.95rem;

  &.ui-fld-mono {
    font-family: var(--mono);
    font-size: 0.88rem;
  }

  &[readonly] {
    cursor: default;
  }

  &:focus ~ label {
    color: var(--accent);
  }
}

.ui-fld-b > label {
  position: absolute;
  top: 50%;
  left: 0;
  max-width: 100%;
  overflow: hidden;
  transform: translateY(-50%);
  color: var(--muted);
  font-size: 0.95rem;
  font-weight: 400;
  text-overflow: ellipsis;
  white-space: nowrap;
  pointer-events: none;
  transition: top 0.14s ease, font-size 0.14s ease, transform 0.14s ease;
}

/* focused or filled: the label moves up and shrinks */
.ui-fld-in:focus ~ label,
.ui-fld-in:not(:placeholder-shown) ~ label {
  top: 9px;
  transform: none;
  font-size: 0.72rem;
  letter-spacing: 0.02em;
}

.ui-fld.ui-bad .ui-fld-in ~ label {
  color: var(--err);
}

.ui-fld-t {
  display: inline-flex;
  flex: none;
  align-items: center;
  gap: 2px;
}

.ui-fld-h {
  padding: 0 var(--ui-pad-card);
  color: var(--muted);
  font-size: 0.8rem;
  line-height: 1.3;

  &.ui-err {
    color: var(--err);
  }
}

.ui-unit {
  padding-right: var(--ui-gap-m);
  color: var(--muted);
  white-space: nowrap;
}

/* compact: a line high, the label is the placeholder */
.ui-fldw.ui-compact {
  display: inline-block;
  width: 280px;

  &.ui-narrow {
    width: 120px;
  }
}

.ui-compact .ui-fld {
  height: 36px;
  min-height: 0;
  margin: 0;
}

.ui-compact .ui-fld-b {
  display: flex;
  align-items: center;
}

.ui-compact .ui-fld-b > label {
  display: none;
}

.ui-compact .ui-fld-in {
  height: 34px;
  padding: 0;

  &::placeholder {
    color: var(--muted);
    opacity: 1;
  }
}

/* without motion the label stays up, so nothing moves when the field is focused */
@media (prefers-reduced-motion: reduce) {
  .ui-fld,
  .ui-fld-b > label {
    transition: none;
  }

  .ui-fld-b > label {
    top: 9px;
    transform: none;
    font-size: 0.72rem;
  }

  .ui-fld-in {
    padding-top: 22px;

    &::placeholder {
      color: transparent;
    }
  }
}

:root[data-motion="0"] .ui-fld-b > label {
  transition: none;
}
</style>
