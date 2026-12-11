<script setup lang="ts">
import { computed, onBeforeUnmount, ref } from "vue"
import { useI18n } from "vue-i18n"
import type { AskQuestion, PendingQuestion, QuestionAnswer } from "../../../rpc/protocol"
import { RpcError } from "../../../rpc/client"
import { useChatStore } from "../../../stores/chat"
import { useComposerDrafts } from "./composer-drafts"

/**
 * The `ask_user` prompt: it takes the composer's place and asks the questions
 * of one waiting call one at a time, as the TUI does. Choosing an option of a
 * one-choice question with the pointer moves on to the next; Next moves on
 * from the others, Back returns, and the last question's "Send answers"
 * answers the call. "Decline" answers it with no answers. The prompt closes
 * when the batch's result reaches the timeline, so a rejected or late answer
 * keeps the form for another try. The choices and words, the question on
 * show, and whether the answers went stay with the call while another page
 * shows.
 */
const props = defineProps<{ sessionId: string; question: PendingQuestion }>()
const { t } = useI18n()
const chat = useChatStore()
const drafts = useComposerDrafts()
const busy = ref(false)
const error = ref("")
const draftKey = computed(() => `session:${props.sessionId}:question:${JSON.stringify([props.question.branchId, props.question.requestId, props.question.callId])}`)
const kept = computed(() => drafts.keep(draftKey.value, () => ({ selected: {} as Record<string, string[]>, typed: {} as Record<string, string>, step: 0, sent: false })))
const selected = computed(() => kept.value.selected)
const typed = computed(() => kept.value.typed)
const sent = computed(() => kept.value.sent)
const total = computed(() => props.question.questions.length)
const step = computed({ get: () => Math.min(kept.value.step, total.value - 1), set: (value) => { kept.value.step = value } })
const current = computed(() => props.question.questions[step.value]!)
const last = computed(() => step.value === total.value - 1)
const badge = computed(() => sent.value ? t("question.sent") : total.value > 1 ? `${t("question.awaitingAnswer")} ${step.value + 1}/${total.value}` : t("question.awaitingAnswer"))
const radioGroup = (question: AskQuestion) => `question-${props.question.callId}-${question.id}`
/** When the pointer last went down on an option; keys that move through the options choose without moving on. */
let pointedAt = Number.NEGATIVE_INFINITY
onBeforeUnmount(() => {
  const { branchId, requestId, callId } = props.question
  if (chat.views[props.sessionId]?.questions.some((ask) => ask.branchId === branchId && ask.requestId === requestId && ask.callId === callId) !== true) drafts.forget(draftKey.value)
})

function typedAnswer(question: AskQuestion): string | undefined {
  const text = (typed.value[question.id] ?? "").trim()
  return question.allowCustom && text !== "" ? text : undefined
}

function answered(question: AskQuestion): boolean {
  return (selected.value[question.id]?.length ?? 0) > 0 || typedAnswer(question) !== undefined
}

const complete = computed(() => props.question.questions.every(answered))

function point(): void {
  pointedAt = performance.now()
}

function choose(question: AskQuestion, label: string): void {
  const chosen = selected.value[question.id] ?? []
  const pointed = performance.now() - pointedAt < 1000
  pointedAt = Number.NEGATIVE_INFINITY
  if (!question.multiSelect) {
    selected.value[question.id] = [label]
    typed.value[question.id] = ""
    if (pointed && !last.value) step.value += 1
  } else selected.value[question.id] = chosen.includes(label) ? chosen.filter((item) => item !== label) : [...chosen, label]
}

function next(): void {
  if (!last.value && answered(current.value)) step.value += 1
}

function back(): void {
  if (step.value > 0) step.value -= 1
}

/** Enter in the typed answer: on to the next question, or the answers from the last. */
function submit(): void {
  if (last.value) void send(false)
  else next()
}

function typeAnswer(question: AskQuestion, text: string): void {
  typed.value[question.id] = text
  if (!question.multiSelect && text.trim() !== "") selected.value[question.id] = []
}

function answers(): QuestionAnswer[] {
  return props.question.questions.map((question) => {
    const custom = typedAnswer(question)
    return { questionId: question.id, selected: selected.value[question.id] ?? [], ...(custom === undefined ? {} : { custom }) }
  })
}

async function send(decline: boolean): Promise<void> {
  const target = kept.value
  if (busy.value || target.sent || (!decline && !complete.value)) return
  busy.value = true
  error.value = ""
  try {
    await chat.answerQuestion(props.sessionId, props.question, decline ? undefined : answers())
    target.sent = true
  } catch (cause) {
    error.value = cause instanceof RpcError && cause.appError === "question_not_pending" ? t("question.notPending") : cause instanceof Error && cause.message ? cause.message : t("question.failed")
  } finally {
    busy.value = false
  }
}
</script>

<template>
  <article class="prompt-card" data-inline-interaction-prompt>
    <header class="prompt-header">
      <h2 class="prompt-title"><span class="wordmark prompt-brand" role="img" aria-label="Lacus"></span>{{ total > 1 ? t("question.titleMany", { count: total }) : t("question.title") }}</h2>
      <span class="ui-badge" data-tone="warning">{{ badge }}</span>
    </header>

    <form class="question-list" @submit.prevent="submit">
      <fieldset :key="current.id" class="question-item" :disabled="busy || sent">
        <legend>
          <span v-if="current.header" class="question-header">{{ current.header }}</span>
          {{ current.question }}
          <small v-if="current.multiSelect" class="question-hint">{{ t("question.selectMany") }}</small>
        </legend>
        <label v-for="option in current.options" :key="option.label" class="question-option" @pointerdown="point">
          <input
            :type="current.multiSelect ? 'checkbox' : 'radio'"
            :name="radioGroup(current)"
            :checked="(selected[current.id] ?? []).includes(option.label)"
            @change="choose(current, option.label)"
          >
          <span class="question-option-text">
            <span class="question-option-label">{{ option.label }}<span v-if="option.recommended" class="ui-badge" data-tone="primary" data-size="sm">{{ t("question.recommended") }}</span></span>
            <small v-if="option.description" class="question-option-description">{{ option.description }}</small>
          </span>
        </label>
        <input
          v-if="current.allowCustom"
          class="ui-field question-other"
          data-size="md"
          type="text"
          :value="typed[current.id] ?? ''"
          :placeholder="t('question.otherPlaceholder')"
          :aria-label="t('question.other')"
          @input="typeAnswer(current, ($event.target as HTMLInputElement).value)"
        >
      </fieldset>
    </form>

    <p v-if="error" class="prompt-error" role="alert">{{ error }}</p>
    <div class="prompt-buttons">
      <button type="button" class="ui-button" data-size="md" data-variant="ghost" :disabled="busy || sent" @click="send(true)">{{ t("question.decline") }}</button>
      <button v-if="step > 0" type="button" class="ui-button" data-size="md" data-variant="ghost" :disabled="busy || sent" @click="back">{{ t("question.back") }}</button>
      <button v-if="!last" type="button" class="ui-button" data-size="md" data-variant="primary" :disabled="busy || sent || !answered(current)" @click="next">{{ t("question.next") }}</button>
      <button v-else type="button" class="ui-button" data-size="md" data-variant="primary" :disabled="busy || sent || !complete" @click="send(false)">{{ t("question.submit") }}</button>
    </div>
  </article>
</template>

<style scoped>
.question-list { display: grid; gap: var(--space-3); margin-top: var(--space-3); }
.question-item { min-width: 0; margin: 0; padding: 0; border: 0; }
.question-item legend { margin-bottom: var(--space-2); font-size: var(--text-sm); font-weight: var(--weight-medium); }
.question-header { margin-right: var(--space-2); color: var(--muted-foreground); }
.question-hint { margin-left: var(--space-2); color: var(--muted-foreground); font-weight: var(--weight-regular); }
.question-option { display: flex; align-items: flex-start; gap: var(--space-2); padding: var(--space-1) 0; font-size: var(--text-sm); cursor: pointer; }
.question-option-text { display: grid; min-width: 0; gap: 2px; }
.question-option-label { display: flex; flex-wrap: wrap; align-items: center; gap: var(--space-2); }
.question-option-description { color: var(--muted-foreground); }
.question-other { margin-top: var(--space-2); width: 100%; }
</style>
