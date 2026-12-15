<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- One section of settings: its heading, then its rows (UiSetRow). Use this on a settings page (a row-high heading that
     can fold, an anchor, sections 28px apart); a titled part of any other page or dialog is UiSection. UiSetGap splits it into groups without a second
     heading. id: the anchor the search and the sidebar jump to. foldable: the heading is a button with a chevron that
     opens and closes the rows (v-model:open, closed by default). -->
<script setup lang="ts">
import UiIcon from './UiIcon.vue'

defineProps<{ title: string; id?: string | undefined; foldable?: boolean | undefined }>()
const open = defineModel<boolean | undefined>('open', { default: false })
</script>

<template>
  <section :id="id" class="ui-setsec">
    <h3 v-if="!foldable" class="ui-setsh">{{ title }}</h3>
    <h3 v-else class="ui-setsh ui-gsfold">
      <button type="button" :aria-expanded="open" @click="open = !open">
        {{ title }}<UiIcon name="chev" :size="16" :class="{ 'ui-on': open }" />
      </button>
    </h3>
    <slot v-if="!foldable || open" />
  </section>
</template>

<style>
/* a section is a card: its heading is the head of the card, its rows fill it */
.ui-setsec {
  overflow: hidden;
  border-radius: var(--ui-r-card);
  background: var(--raise);
  scroll-margin-top: 4px;

  & + & {
    margin-top: var(--ui-gap-l);
  }

  [data-hc="1"] & {
    border: 1px solid var(--line);
  }
}

/* the heading of a section of settings */
.ui-setsh {
  display: flex;
  align-items: center;
  height: 44px;
  margin: 0;
  padding: 0 16px;
  border: 0;
  border-bottom: 1px solid var(--line);
  background: none;
  color: var(--text);
  font-size: 15px;
  font-weight: 700;

  /* a foldable heading: the whole line is the button, the chevron at the end turns when it is open */
  &.ui-gsfold {
    padding: 0;

    > button {
      all: unset;
      box-sizing: border-box;
      display: flex;
      align-items: center;
      justify-content: space-between;
      width: 100%;
      height: 100%;
      padding: 0 16px;
      cursor: pointer;

      &:focus-visible {
        outline: 2px solid var(--accent);
      }

      > .ui-on {
        transform: rotate(90deg);
      }
    }
  }
}
</style>
