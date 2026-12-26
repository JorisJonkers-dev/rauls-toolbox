<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- How far a track, a part or a source is: the percentage, the bar, the number of each stage, and a note when there is one.
     With a title it is a card among others, and with an address the whole card leads there. Without a title it stands under
     the title of its page. A track without a feature says that its list is being made. -->
<script setup lang="ts">
import type { Counts } from '../data'
import { MOST_DONE_FIRST, NO_LIST, notes, STAGE_WORDS } from '../words'
import StageBar from './StageBar.vue'
import StageShare from './StageShare.vue'

defineProps<{
  counts: Counts
  /* what the numbers are of, for somebody who does not see them */
  of: string
  title?: string | undefined
  summary?: string | undefined
  href?: string | undefined
  /* the card stands under a heading of its page */
  under?: boolean
}>()
</script>

<template>
  <div class="s-card" :class="{ 's-whole': !title }">
    <div v-if="title" class="s-card-head">
      <div>
        <component :is="under ? 'h3' : 'h2'" class="s-name">
          <a v-if="href" :href="href">{{ title }}</a><template v-else>{{ title }}</template>
        </component>
        <p v-if="summary">{{ summary }}</p>
      </div>
      <StageShare v-if="counts.total" :counts="counts" />
    </div>
    <p v-if="!counts.total" class="s-none">{{ NO_LIST }}</p>
    <template v-else>
      <StageShare v-if="!title" :counts="counts"> features are built</StageShare>
      <StageBar :counts="counts" :of="of" />
      <div>
        <ul class="s-numbers">
          <li v-for="stage in MOST_DONE_FIRST" :key="stage" class="s-mark" :class="`s-is-${stage}`">
            <b>{{ counts[stage] }}</b> <span>{{ STAGE_WORDS[stage] }}</span>
          </li>
        </ul>
        <p v-if="notes(counts).length" class="s-note">{{ notes(counts).join(', ') }}</p>
      </div>
    </template>
  </div>
</template>

<style>
.s-numbers {
  display: flex;
  flex-wrap: wrap;
  gap: 8px 16px;
  justify-content: space-between;
  margin: 18px 0 0;
  padding: 0;
  color: var(--muted);
  font-size: 0.8125rem;
  list-style: none;

  > li {
    display: grid;
    grid-template-columns: auto 1fr;
    gap: 0 7px;
    align-items: center;
    margin: 0;

    > b {
      color: var(--text);
      font-size: 0.9375rem;
      font-weight: 600;
    }

    > span {
      grid-column: 1 / -1;
    }
  }

  + .s-note {
    margin-top: 14px;
  }
}

.s-none {
  grid-row: 2 / -1;
  margin: 16px 0 0;
  font-weight: 600;
}

/* under the title of a page: the number and its words on one line */
.s-whole {
  margin: 24px 0 0;

  > .s-share {
    display: flex;
    flex-wrap: wrap;
    gap: 4px 14px;
    align-items: baseline;
    font-size: 1rem;
    text-align: left;

    > b {
      font-size: 2.75rem;
    }
  }

  > .s-none {
    margin: 0;
  }

  @media (width > 640px) {
    .s-numbers {
      gap: 8px 40px;
      justify-content: start;
    }
  }
}
</style>
