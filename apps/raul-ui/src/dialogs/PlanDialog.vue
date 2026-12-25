<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The one dialog for every change (parts/change.ts): what would change, one line each, what the job wants to know, and the
     button that does it. While Raul makes the plan, and while it makes the change, a bar shows how far it is. A plan that was out
     of date is shown again with the reason. When the job says that another one comes first, the button is for that one; without one it
     opens the page that helps, when there is one. Closing it while the change is made lets the change go on. -->
<script setup lang="ts">
import type { Question } from '../parts/change'
import { computed } from 'vue'
import { changes } from '../parts/change'
import { barOf, endOf, UNANSWERED } from '../parts/jobRun'
import { plainText } from '../service'
import { UiButton, UiChoice, UiDialog, UiLines, UiNotice, UiSetRow, UiSettings, UiSwitch, UiText, UiTimeBar } from '../ui'

const c = computed(() => changes.open.value)
const v = computed(() => {
  const change = c.value
  if (!change) return null
  const run = change.run.value
  const lines = change.plan?.changes.map(plainText) ?? []
  return {
    busy: change.step === 'planning' || change.step === 'doing',
    doing: change.step === 'doing',
    asking: change.step === 'asking',
    bar: barOf(run),
    unanswered: run.unanswered,
    stopping: run.phase === 'stopping',
    /* a job that finds nothing to do has nothing to say yes to */
    nothing: change.step === 'asking' && !!change.plan && !lines.length,
    blind: change.step === 'asking' && !change.plan,
    lines,
    end: change.step === 'refused'
      ? endOf(run)
      : null,
    first: changes.titleOf(change.first),
    helps: change.step === 'refused'
      ? change.helps
      : null,
    again: plainText(change.again),
    questions: change.step === 'doing'
      ? []
      : change.questions.filter((q) => !q.refused || change.step === 'refused' || q.param in change.request),
  }
})
function chosen(q: Question): string {
  const now = c.value?.request[q.param]
  return typeof now === 'string'
    ? now
    : q.options?.[0]?.[0] ?? ''
}
</script>

<template>
  <UiDialog v-if="c && v" :title="c.title" size="wide" still @close="changes.close()">
    <UiNotice v-if="v.again" kind="warn" inline text="This is a new plan: the last one was not carried out" :details="v.again" />
    <UiTimeBar v-if="v.busy" v-bind="v.bar" :label="v.doing ? undefined : 'Looking what would change'" />
    <UiNotice v-if="v.unanswered" kind="warn" inline :text="UNANSWERED.text" :details="UNANSWERED.details" />
    <UiNotice v-if="v.end" :kind="v.end.kind" inline :text="v.end.title" :details="v.end.why" />
    <UiText v-if="v.nothing" spacing="block" text="Nothing to change: it is like this already." />
    <UiText v-if="c.next && !v.doing" spacing="block" :text="`This comes first. After it you are asked: ${c.next}`" />
    <UiNotice
      v-if="v.blind" kind="warn" inline text="This changes something on your computer."
      details="Raul cannot say beforehand what: that is up to the command."
    />
    <UiLines v-if="v.lines.length" :lines="v.lines" label="What will change" />
    <UiText v-if="c.note && v.lines.length" spacing="block" :text="c.note" />
    <UiSettings v-if="v.questions.length">
      <template v-for="q in v.questions" :key="q.param">
        <UiChoice
          v-if="q.options" :label="q.label" :opts="q.options.map(([id, label, text = '']) => [id, label, text])" :model-value="chosen(q)"
          @update:model-value="changes.answer(q.param, $event)"
        />
        <UiSetRow v-else :label="q.label" :help="q.help">
          <UiSwitch
            :label="q.label" :model-value="c.request[q.param] === true"
            @update:model-value="changes.answer(q.param, $event === true)"
          />
        </UiSetRow>
      </template>
    </UiSettings>
    <template #actions>
      <template v-if="v.doing">
        <UiButton kind="ghost" label="Cancel" :dis="v.stopping && !v.unanswered" @click="c.run.cancel()" />
        <UiButton label="Hide" title="It goes on, and you are told when it is done" @click="changes.close()" />
      </template>
      <template v-else-if="(v.nothing && !c.next) || v.end">
        <UiButton v-if="v.end" kind="ghost" label="Try again" @click="changes.retry()" />
        <UiButton :kind="v.first || v.helps ? 'ghost' : 'primary'" label="Close" @click="changes.close()" />
        <UiButton v-if="v.first" kind="primary" :label="`${v.first}…`" data-test="do-first" @click="changes.doFirst()" />
        <UiButton v-else-if="v.helps" kind="primary" :label="v.helps.label" act="nav" :arg="v.helps.page" @click="changes.close()" />
      </template>
      <template v-else>
        <UiButton kind="ghost" label="Cancel" @click="changes.close()" />
        <UiButton
          kind="primary" :danger="c.danger" :label="v.blind ? 'Start anyway' : c.ok" :dis="!v.asking"
          @click="changes.goOn()"
        />
      </template>
    </template>
  </UiDialog>
</template>
