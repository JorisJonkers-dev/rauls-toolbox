<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The INI files of the game: the files on the left (the mods' own under From mods), the lines of the open file on the
     right, grouped by [Section] under a search field. A line is a fixed value (set by an option, with a link to it, or
     by a mod, with a tag) or one to edit. The files are names, the lines are data: the page maps them to its actions.
     file / q are v-model; edit gives a line's id and its new text, go the id of the option a line links to. -->
<script setup lang="ts">
import UiButton from './UiButton.vue'
import UiField from './UiField.vue'
import UiSearch from './UiSearch.vue'
import UiSetRow from './UiSetRow.vue'
import UiTag from './UiTag.vue'

export interface IniLine {
  id: string
  key: string
  value: string
  /* edit: a text field; else the value shows muted */
  edit?: boolean | undefined
  /* hl: the line the user was sent to */
  hl?: boolean | undefined
  /* tag: a warning tag after the value (Edited here, Overridden by Look) */
  tag?: string | undefined
  /* link: the id of the option that sets this line; the link button gives its title */
  link?: string | undefined
  linkTitle?: string | undefined
  /* k: the focus key of the field */
  k?: string | undefined
}
export interface IniSection { name: string; lines: IniLine[] }
defineProps<{
  files: string[]
  mods: string[]
  none: string
  ph: string
  sections: IniSection[]
  /* ro: a note after the search field (Read only: the mod owns this file) */
  ro?: string | undefined
  empty: string
}>()
const emit = defineEmits<{ edit: [id: string, value: string]; go: [id: string] }>()
const file = defineModel<string>('file', { required: true })
const q = defineModel<string>('q', { default: '' })
</script>

<template>
  <div class="ui-ini">
    <div class="ui-ini-files" role="group" aria-label="INI files">
      <div class="ui-ini-sub">INI files</div>
      <button
        v-for="n in files" :key="n" type="button" class="ui-ini-f" :class="{ 'ui-ini-on': n === file }" :aria-current="n === file"
        @click="file = n"
      >
        <span class="ui-ini-fn">{{ n }}</span>
      </button>
      <div class="ui-ini-sub">From mods</div>
      <button
        v-for="n in mods" :key="n" type="button" class="ui-ini-f" :class="{ 'ui-ini-on': n === file }" :aria-current="n === file"
        @click="file = n"
      >
        <span class="ui-ini-fn">{{ n }}</span>
      </button>
      <div v-if="!mods.length" class="ui-ini-none">{{ none }}</div>
    </div>
    <div class="ui-ini-main">
      <div class="ui-ini-head">
        <UiSearch v-model="q" label="Search lines" :ph="ph" grow />
        <span v-if="ro" class="ui-ini-ro">{{ ro }}</span>
      </div>
      <div v-if="!sections.length" class="ui-ini-none">{{ empty }}</div>
      <template v-for="s in sections" :key="s.name">
        <div class="ui-ini-sec">[{{ s.name }}]</div>
        <UiSetRow v-for="l in s.lines" :key="l.id" :label="l.key" :for-id="`ini-${l.id}`" mono :dim="!l.edit" :hl="l.hl">
          <UiField
            v-if="l.edit" :id="`ini-${l.id}`" :model-value="l.value" :label="l.key" :k="l.k" mono compact data-tour="ini-field"
            @update:model-value="emit('edit', l.id, $event ?? '')"
          />
          <span v-else class="ui-ini-v">{{ l.value }}</span>
          <UiTag v-if="l.tag" :label="l.tag" tone="warn" />
          <UiButton
            v-if="l.link" kind="ghost" icon="link" :title="l.linkTitle" @click="emit('go', l.link)"
          />
        </UiSetRow>
      </template>
    </div>
  </div>
</template>

<style>
.ui-ini {
  display: grid;
  grid-template-columns: 160px minmax(0, 1fr);
  gap: var(--ui-gap-l);
  align-items: start;
}

.ui-ini-files {
  display: flex;
  flex-direction: column;
  gap: 2px;
}

.ui-ini-sub {
  padding: var(--ui-gap-l) 10px var(--ui-gap-s);
  color: var(--muted);
  font-size: 0.8rem;
  font-weight: 600;
}

.ui-ini-f {
  display: flex;
  align-items: center;
  min-width: 0;
  height: var(--h);
  padding: 0 var(--ui-gap-m);
  overflow: hidden;
  border-radius: var(--btn-r);
  color: var(--muted);
  font-size: 0.86rem;
  text-align: left;

  &:hover {
    color: var(--text);
  }

  &.ui-ini-on {
    background: var(--raise2);
    color: var(--text);
  }
}

.ui-ini-fn {
  overflow: hidden;
  font-family: var(--mono);
  font-size: 0.9em;
  text-overflow: ellipsis;
  user-select: text;
  white-space: nowrap;
}

.ui-ini-none {
  padding: var(--ui-gap-m) 10px;
  color: var(--muted);
  font-size: 0.9rem;
}

.ui-ini-main {
  min-width: 0;
}

.ui-ini-head {
  display: flex;
  align-items: center;
  gap: var(--ui-gap-l);
  padding-bottom: var(--ui-gap-s);
}

.ui-ini-ro {
  color: var(--muted);
}

/* the [Section] line */
.ui-ini-sec {
  padding: var(--ui-gap-l) 6px var(--ui-gap-s);
  color: var(--muted);
  cursor: text;
  font-family: var(--mono);
  font-size: 0.82rem;
  font-weight: 600;
  user-select: text;
}

.ui-ini-v {
  color: var(--muted);
  font-family: var(--mono);
  font-size: 0.9em;
  font-weight: 400;
  cursor: text;
  user-select: text;
}
</style>
