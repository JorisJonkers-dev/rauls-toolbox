<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The gallery's top bar: the brand, Back and Forward, the profile chip, search, and Play (#play). Setup passes setup: only the
     brand and a Setup chip. -->
<script setup lang="ts">
import UiButton from './UiButton.vue'
import UiIcon from './UiIcon.vue'

defineProps<{
  setup?: boolean | undefined
  profile?: string | undefined
  canBack?: boolean | undefined
  canFwd?: boolean | undefined
  profileOpen?: boolean | undefined
}>()
/* profile: the chip was pressed; its menu goes next to it */
const emit = defineEmits<{ profile: [chip: HTMLElement] }>()
function chip(ev: MouseEvent): void {
  if (ev.currentTarget instanceof HTMLElement) emit('profile', ev.currentTarget)
}
</script>

<template>
  <header class="ui-top">
    <div class="ui-top-brand"><UiIcon name="app" :size="22" />Raul's Toolbox</div>
    <span v-if="setup" class="ui-top-chip ui-top-still">Setup</span>
    <template v-else>
      <span class="ui-top-hist" role="group" aria-label="History">
        <UiButton kind="ghost" place="nav" icon="back" act="histBack" k="histback" title="Back (Alt+Left)" :dis="!canBack" />
        <UiButton kind="ghost" place="nav" icon="chev" act="histFwd" title="Forward (Alt+Right)" :dis="!canFwd" />
      </span>
      <button
        type="button" class="ui-top-chip" data-k="profMenu:top" data-tour="profile-menu" aria-haspopup="menu"
        :aria-expanded="!!profileOpen" @click="chip"
      >
        <UiIcon name="user" :size="16" />Profile <b>{{ profile }}</b><UiIcon name="chevd" :size="14" />
      </button>
    </template>
    <span class="ui-top-sp" />
    <template v-if="!setup">
      <!-- the search: a field in the middle of the bar; a click or Ctrl K opens the palette -->
      <button type="button" class="ui-top-search" data-act="palette" data-arg="" data-k="palette:" aria-label="Search (Ctrl K)">
        <UiIcon name="search" :size="16" /><span class="ui-top-search-l">Search pages, mods and settings</span><kbd class="ui-top-kbd">Ctrl K</kbd>
      </button>
      <span class="ui-top-sp" />
      <span class="ui-top-play"><slot name="play" /></span>
    </template>
  </header>
</template>

<style>
.ui-top {
  grid-column: 1 / 3;
  display: flex;
  align-items: center;
  gap: var(--ui-gap-m);
  min-width: 0;
  margin: 8px 8px 0;
  padding: 0 10px 0 16px;
  border-radius: var(--ui-r-top);
  background: var(--raise);
  container-type: inline-size;

  [data-hc="1"] & {
    border: 1px solid var(--line);
  }
}

.ui-top-brand {
  display: flex;
  align-items: center;
  flex: none;
  gap: var(--ui-gap-m);
  margin-right: 10px;
  color: var(--brand);
  font-weight: 700;
  white-space: nowrap;

  @container (max-width: 600px) {
    gap: 0;
    font-size: 0;

    svg {
      margin-right: var(--ui-gap-s);
    }
  }
}

/* the profile chip, and the Setup chip (still: it does nothing) */
.ui-top-chip {
  display: inline-flex;
  align-items: center;
  flex: none;
  gap: var(--btn-ig);
  height: var(--btn-hs);
  padding: 0 var(--btn-pxs);
  border-radius: var(--btn-r);
  color: var(--muted);
  line-height: 1;
  white-space: nowrap;

  &:hover {
    background: var(--raise2);
    color: var(--text);
  }

  b {
    color: var(--text);
    font-weight: 600;
  }

  > svg {
    flex: none;
    display: block;
  }

  &.ui-top-still {
    cursor: default;
  }
}

.ui-top-hist {
  display: inline-flex;
  gap: var(--ui-gap-m);
  margin: 0 var(--ui-gap-m) 0 -4px;
}

.ui-top-sp {
  flex: 1;
}

.ui-top-search {
  display: flex;
  align-items: center;
  flex: 0 1 360px;
  min-width: 0;
  gap: var(--ui-gap-m);
  height: var(--btn-h);
  padding: 0 6px 0 10px;
  border: 1px solid var(--line);
  border-radius: var(--btn-r);
  background: var(--bg);
  color: var(--muted);
  white-space: nowrap;
  cursor: text;
  transition: border-color 0.15s, color 0.15s;

  &:hover {
    border-color: var(--ctl);
    color: var(--text);
  }

  > svg {
    flex: none;
    display: block;
  }

  /* a narrow window: only the glass is left */
  @container (max-width: 640px) {
    flex: none;

    .ui-top-search-l,
    .ui-top-kbd {
      display: none;
    }
  }
}

.ui-top-search-l {
  flex: 1;
  min-width: 0;
  overflow: hidden;
  font-weight: 400;
  text-align: left;
  text-overflow: ellipsis;
}

/* the key that opens it: a small key cap at the end of the field */
.ui-top-kbd {
  flex: none;
  padding: 2px 6px;
  border-radius: var(--ui-r-row);
  background: var(--raise2);
  color: var(--muted);
  font-family: var(--mono);
  font-size: 0.72rem;
  white-space: nowrap;
}

/* Play, at the right, at one width whatever its label */
.ui-top-play {
  display: flex;
  flex: none;
  justify-content: flex-end;
  width: 150px;
  margin-left: var(--ui-gap-s);
}
</style>
