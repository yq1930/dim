<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, useId } from "vue"
import { useI18n } from "vue-i18n"
import type { PendingPlan } from "../../../rpc/protocol"
import { RpcError } from "../../../rpc/client"
import { useChatStore } from "../../../stores/chat"
import ChatMarkdown from "../../../components/ChatMarkdown.vue"
import { useComposerDrafts } from "./composer-drafts"
import { takeFocus } from "./prompt-focus"

/**
 * The `exit_plan_mode` review: it takes the composer's place and shows the
 * submitted plan. Approving ends plan mode so the agent carries the plan out;
 * keeping on planning sends it back with the typed feedback. Feedback typed
 * before approving goes into the line first as a steer, since the approval
 * itself carries none, so the model reads it with the approval. The card
 * closes when the call's result reaches the timeline; its feedback, and
 * whether the decision went, stay with the call while another page shows.
 */
/** `keyboard`: this pane owns the keyboard, so the card takes focus as it replaces the composer. */
const props = defineProps<{ sessionId: string; review: PendingPlan; keyboard?: boolean }>()
const { t } = useI18n()
const card = ref<HTMLElement>()
const titleId = useId()
onMounted(() => { if (props.keyboard === true) takeFocus(card.value) })
const chat = useChatStore()
const drafts = useComposerDrafts()
const draftKey = computed(() => `session:${props.sessionId}:plan:${JSON.stringify([props.review.branchId, props.review.requestId, props.review.callId])}`)
const kept = computed(() => drafts.keep(draftKey.value, () => ({ feedback: "", steered: false, sent: false })))
const feedback = computed({ get: () => kept.value.feedback, set: (value) => { kept.value.feedback = value } })
const sent = computed(() => kept.value.sent)
const busy = ref(false)
const error = ref("")
onBeforeUnmount(() => {
  const { branchId, requestId, callId } = props.review
  if (chat.views[props.sessionId]?.reviews.some((plan) => plan.branchId === branchId && plan.requestId === requestId && plan.callId === callId) !== true) drafts.forget(draftKey.value)
})

async function decide(approved: boolean): Promise<void> {
  const target = kept.value
  if (busy.value || target.sent) return
  busy.value = true
  error.value = ""
  try {
    const notes = target.feedback.trim()
    if (approved && notes !== "" && !target.steered) {
      await chat.submit(props.sessionId, props.review.branchId, notes, undefined, "steer")
      target.steered = true
    }
    await chat.reviewPlan(props.sessionId, props.review, approved, target.feedback)
    target.sent = true
  } catch (cause) {
    error.value = cause instanceof RpcError && cause.appError === "plan_not_pending" ? t("plan.notPending") : cause instanceof Error && cause.message ? cause.message : t("plan.failed")
  } finally {
    busy.value = false
  }
}
</script>

<template>
  <article ref="card" class="prompt-card" tabindex="-1" :aria-labelledby="titleId" data-inline-interaction-prompt>
    <header class="prompt-header">
      <h2 :id="titleId" class="prompt-title"><span class="wordmark prompt-brand" role="img" aria-label="Lacus"></span>{{ t("plan.title") }}</h2>
      <span class="ui-badge" data-tone="warning">{{ sent ? t("plan.sent") : t("plan.awaiting") }}</span>
    </header>
    <div class="plan-body">
      <ChatMarkdown :content="review.plan" :final="true" :message-id="`plan-${review.requestId}-${review.callId}`" />
    </div>
    <textarea v-model="feedback" class="ui-field plan-feedback" rows="2" :placeholder="t('plan.feedbackPlaceholder')" :aria-label="t('plan.feedback')" :disabled="busy || sent" />
    <p v-if="error" class="prompt-error" role="alert">{{ error }}</p>
    <div class="prompt-buttons">
      <button type="button" class="ui-button" data-size="md" data-variant="ghost" :disabled="busy || sent" @click="decide(false)">{{ t("plan.keepPlanning") }}</button>
      <button type="button" class="ui-button" data-size="md" data-variant="primary" :disabled="busy || sent" @click="decide(true)">{{ t(feedback.trim() === "" ? "plan.approve" : "plan.approveWithNotes") }}</button>
    </div>
  </article>
</template>

<style scoped>
.plan-body { max-height: min(50vh, 420px); margin-top: var(--space-3); overflow-y: auto; overscroll-behavior: contain; }
.plan-feedback { width: 100%; margin-top: var(--space-3); resize: vertical; }
</style>
