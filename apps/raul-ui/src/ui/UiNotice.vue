<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The gallery's notice: icon, one short sentence, a Details link when there is more, at most one action on the line
     (#action). Details opens the shared dialog with the text (#details, or details) and any more buttons (#more).
     inline: the text sits under the sentence (in a dialog, or where a title and a line belong together) and there is no
     Details link; #action may hold several buttons, kept at the end.
     focus: it takes the focus when it appears, for a question about what the player just did. The notice takes it and not its
     button, so a key that is held down does not answer the question. -->
<script setup lang="ts">
import { computed, inject, onMounted, ref, useSlots, useTemplateRef } from 'vue'
import { PLACE, providePlace, toValue } from './context'
import UiButton from './UiButton.vue'
import UiDialog from './UiDialog.vue'
import UiIcon from './UiIcon.vue'
import UiLink from './UiLink.vue'

const p = defineProps<{
  kind: 'info' | 'ok' | 'warn' | 'err' | 'acc'
  text: string
  details?: string | undefined
  title?: string | undefined
  icon?: string | undefined
  inline?: boolean | undefined
  /* spin: the icon turns, for a notice about work that is going on (kind acc) */
  spin?: boolean | undefined
  focus?: boolean | undefined
}>()

/* in a panel the notice brings no margin of its own: the panel's gap is its room */
const where = toValue(inject(PLACE, undefined))
providePlace('notice')

const ICON = {
  info: 'info',
  ok: 'ok',
  warn: 'warn',
  err: 'err',
  acc: 'refresh',
}
const slots = useSlots()
const more = computed(() => !!(p.details || slots.details || slots.more))
const role = computed(() => p.kind === 'err' || p.kind === 'warn'
  ? 'alert'
  : 'status')
const open = ref(false)
const box = useTemplateRef<HTMLElement>('box')
onMounted(() => {
  if (p.focus) box.value?.focus()
})
</script>

<template>
  <div v-if="inline" ref="box" :tabindex="focus ? -1 : undefined" class="ui-notice ui-inl" :class="[`ui-n-${kind}`, where === 'panel' && 'ui-notice-in-panel']" :role="role">
    <UiIcon :name="icon ?? ICON[kind]" :cls="spin ? 'spin' : ''" />
    <span class="ui-nb"><span class="ui-nt">{{ text }}</span><span v-if="details || $slots.details" class="ui-nd"><slot name="details">{{ details }}</slot></span></span>
    <span v-if="$slots.action" class="ui-na"><slot name="action" /></span>
  </div>
  <div v-else ref="box" :tabindex="focus ? -1 : undefined" class="ui-notice" :class="[`ui-n-${kind}`, where === 'panel' && 'ui-notice-in-panel']" :role="role">
    <UiIcon :name="icon ?? ICON[kind]" :cls="spin ? 'spin' : ''" />
    <span class="ui-nt" :title="text">{{ text }}</span>
    <UiLink v-if="more" label="Details" in-notice @click="open = true" />
    <span v-if="$slots.action" class="ui-na"><slot name="action" /></span>
    <Teleport v-if="open" to="body">
      <UiDialog :title="title ?? text.split(':')[0] ?? text" @close="open = false">
        <div class="ui-ndet"><slot name="details">{{ details }}</slot></div>
        <template #actions>
          <slot name="more" />
          <UiButton :kind="$slots.more ? 'ghost' : 'primary'" label="Close" @click="open = false" />
        </template>
      </UiDialog>
    </Teleport>
  </div>
</template>

<style>
/* the notice: a card with a coloured edge, an icon, one sentence and at most one action */
.ui-notice {
  display: flex;
  align-items: center;
  gap: 10px;
  min-width: 0;
  min-height: 44px;
  margin-bottom: var(--ui-gap-l);
  padding: 6px var(--ui-gap-m) 6px var(--ui-pad-card);
  border-left: 3px solid var(--line);
  border-radius: var(--ui-r-card);
  background: var(--raise);

  &.ui-notice-in-panel {
    margin: 0;
  }

  > svg {
    flex: none;
  }

  &.ui-n-info {
    border-left-color: var(--info);

    > svg {
      color: var(--info);
    }
  }

  &.ui-n-warn {
    border-left-color: var(--warn);

    > svg {
      color: var(--warn);
    }
  }

  &.ui-n-err {
    border-left-color: var(--err);

    > svg {
      color: var(--err);
    }
  }

  &.ui-n-ok {
    border-left-color: var(--ok);

    > svg {
      color: var(--ok);
    }
  }

  &.ui-n-acc {
    border-left-color: var(--accent);

    > svg {
      color: var(--accent);
    }
  }
}

.ui-nt {
  flex: 1 1 0;
  min-width: 10ch;
  overflow: hidden;
  font-weight: 600;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.ui-na {
  display: flex;
  flex: none;
  gap: var(--ui-gap-m);
}

/* inline: the text sits under the sentence, which keeps its own height; with no text the line is centred */
.ui-notice.ui-inl {
  align-items: flex-start;
  padding-top: 10px;
  padding-bottom: 10px;

  > svg {
    margin-top: 2px;
  }

  &:not(:has(.ui-nd)) {
    align-items: center;
    padding-top: 6px;
    padding-bottom: 6px;

    > svg {
      margin-top: 0;
    }
  }

  .ui-na {
    align-self: center;
  }

  .ui-nb {
    display: flex;
    flex: 1;
    flex-direction: column;
    gap: 2px;
    min-width: 0;
  }

  .ui-nt {
    flex: none;
    white-space: normal;
  }

  .ui-nd {
    color: var(--muted);
    font-size: 0.9rem;
  }
}

.ui-ndet {
  color: var(--muted);
  line-height: 1.5;
  user-select: text;
}
</style>
