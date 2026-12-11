<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, ref, watch } from "vue"
import { useI18n } from "vue-i18n"
import type { ApprovalDecision, ApprovalRequest, MemberApprovalDescriptor } from "../../../rpc/protocol"
import { RpcError } from "../../../rpc/client"
import { useChatStore } from "../../../stores/chat"
import { alwaysCommand, fileGrant } from "../../../approvals"
import { approvalKeyDecision } from "../../panes/lines/line-state"
import { diffLines, resolveToolDisplay } from "../transcript/tool-display"
import { useComposerDrafts } from "./composer-drafts"

/**
 * The tool approval prompt: it takes the composer's place, names the action,
 * shows the call's input, and answers Deny or Allow (Enter/y, Escape/n); keys
 * pressed while it comes up, or in a run of typing, answer nothing. A
 * simple command also offers "Always allow" and a file tool offers "Allow for
 * this session"; each saves its rule or grant before it allows. "Reject and
 * say why" steers the operator's words into the line, then denies, so the
 * model reads them with the refusal at that tool result.
 */
const props = defineProps<{
  sessionId: string
  request: ApprovalRequest
  keyboard?: boolean
  rulesAvailable?: boolean
  /** Approvals waiting on the line, this one included; more than one shows this one's place. */
  waiting?: number
}>()
const { t } = useI18n()
const chat = useChatStore()
const drafts = useComposerDrafts()
const pending = ref(false)
const error = ref("")
const draftKey = computed(() => `session:${props.sessionId}:approval:${JSON.stringify([props.request.branchId, props.request.requestId])}`)
const kept = computed(() => drafts.keep(draftKey.value, () => ({ feedback: undefined as string | undefined })))
/** The words sent with a denial; undefined while that field is closed. */
const feedback = computed({ get: () => kept.value.feedback, set: (value) => { kept.value.feedback = value } })
const feedbackField = ref<HTMLInputElement>()

const isMember = computed(() => props.request.call.name === "member_approval_allow")
const sessionGrant = computed(() => !isMember.value && fileGrant(props.request) !== undefined)
const alwaysAllowed = computed(() => !isMember.value && props.rulesAvailable === true && alwaysCommand(props.request) !== undefined)
const member = ref<MemberApprovalDescriptor>()
const loading = ref(false)
const retryable = ref(true)
async function loadMember(): Promise<boolean> {
  loading.value = true
  error.value = ""
  try {
    const detail = await chat.memberApproval(props.sessionId, props.request)
    if (detail.state === "ended") { await chat.respond(props.sessionId, props.request, "deny"); return false }
    member.value = detail.descriptor
    return true
  } catch (cause) {
    member.value = undefined
    retryable.value = !(cause instanceof RpcError && cause.code === -32601)
    error.value = cause instanceof Error ? cause.message : "Cannot review member action"
    return false
  } finally { loading.value = false }
}
const action = computed(() => member.value?.call ?? props.request.call)
const input = computed(() => action.value.input)
const display = computed(() => resolveToolDisplay(action.value.name, input.value))

function text(key: string): string | undefined {
  const value = input.value[key]
  return typeof value === "string" && value.trim() !== "" ? value : undefined
}

const name = computed(() => action.value.name.trim().toLowerCase())
/** The app a computer use call would control. */
const computerApp = computed(() => name.value === "computer" ? text("app") : undefined)
const edit = computed(() => name.value === "edit" ? diffLines(input.value, undefined) : [])
const content = computed(() => name.value === "write" ? text("content") : undefined)
/** Input fields other than the ones a panel already shows. */
const extra = computed(() => Object.entries(input.value)
  .filter(([key]) => !["command", "cwd", "path", "pattern", "oldText", "newText", "content", "query", "url"].includes(key))
  .map(([key, value]) => ({ key, value: typeof value === "string" ? value : JSON.stringify(value) })))

type Choice = ApprovalDecision | "always" | "session"

async function respond(choice: Choice): Promise<void> {
  if (pending.value || (choice === "allow" && isMember.value && (loading.value || member.value === undefined))) return
  pending.value = true
  error.value = ""
  try {
    if (choice === "allow" && isMember.value && !await loadMember()) { pending.value = false; return }
    if (choice === "always") await chat.allowAlways(props.sessionId, props.request)
    else if (choice === "session") await chat.allowForSession(props.sessionId, props.request)
    else await chat.respond(props.sessionId, props.request, choice)
    drafts.forget(draftKey.value)
  } catch (cause) {
    error.value = cause instanceof Error && cause.message ? cause.message : t("prompt.permissionSubmitFailed")
    pending.value = false
  }
}

function openFeedback(): void {
  feedback.value = ""
  void nextTick(() => feedbackField.value?.focus())
}

async function denyWithFeedback(): Promise<void> {
  const words = feedback.value?.trim() ?? ""
  if (words === "") return respond("deny")
  if (pending.value) return
  pending.value = true
  error.value = ""
  try {
    await chat.submit(props.sessionId, props.request.branchId, words, undefined, "steer")
    await chat.respond(props.sessionId, props.request, "deny")
    drafts.forget(draftKey.value)
  } catch (cause) {
    error.value = cause instanceof Error && cause.message ? cause.message : t("prompt.permissionSubmitFailed")
    pending.value = false
  }
}

/** A prompt that comes up while the operator types takes no keys for this long. */
const KEY_GRACE_MS = 600
/** A key this soon after the one before belongs to a run of typing, not to a decision. */
const TYPING_GAP_MS = 400
const MODIFIERS = new Set(["Shift", "Control", "Alt", "Meta", "CapsLock"])
let keysFrom = 0
let lastKeyAt = Number.NEGATIVE_INFINITY

function onKeydown(event: KeyboardEvent): void {
  const now = performance.now()
  const typing = now - lastKeyAt < TYPING_GAP_MS
  if (!MODIFIERS.has(event.key)) lastKeyAt = now
  if (now < keysFrom || typing) return
  const decision = approvalKeyDecision(event, {
    keyboard: props.keyboard,
    pending: pending.value,
    dialogOpen: document.querySelector("dialog[open]") !== null,
  })
  if (decision === undefined) return
  event.preventDefault()
  void respond(decision)
}

let listening = false
function attach(): void {
  if (listening || props.keyboard === false) return
  keysFrom = performance.now() + KEY_GRACE_MS
  lastKeyAt = Number.NEGATIVE_INFINITY
  window.addEventListener("keydown", onKeydown)
  listening = true
}

function detach(): void {
  if (!listening) return
  window.removeEventListener("keydown", onKeydown)
  listening = false
}

onMounted(() => { attach(); if (isMember.value) void loadMember() })
onBeforeUnmount(() => {
  detach()
  if (feedback.value === undefined) drafts.forget(draftKey.value)
})
watch(() => props.keyboard, () => props.keyboard === false ? detach() : attach())
</script>

<template>
  <article class="prompt-card" data-inline-interaction-prompt>
    <header class="prompt-header">
      <h2 class="prompt-title"><span class="wordmark prompt-brand" role="img" aria-label="Lacus"></span>{{ t("prompt.actionRequest", { action: display.labelKey === "prompt.useTool" ? request.call.name : t(display.labelKey) }) }}</h2>
      <span class="ui-badge" data-tone="warning">{{ t("prompt.awaitingApproval") }}<template v-if="(waiting ?? 1) > 1"> 1/{{ waiting }}</template></span>
    </header>
    <p v-if="computerApp" class="prompt-subtitle">{{ t("prompt.computerApp", { app: computerApp }) }}</p>
    <p v-else-if="request.reason" class="prompt-subtitle">{{ request.reason }}</p>

    <div v-if="isMember" class="approval-panel">
      <div class="approval-panel-header">Subagent tool approval · Leader branch: {{ request.branchId }}</div>
      <template v-if="member">
        <p>Member: {{ member.member.agentId }} · Session: {{ member.member.sessionId }} · Branch: {{ member.member.branchId }}</p>
        <p>{{ member.call.name }}: {{ member.reason }}</p>
        <pre class="approval-panel-body">{{ JSON.stringify(member.call.input, null, 2) }}</pre>
      </template>
      <p v-else>{{ loading ? "Loading member action..." : "Cannot review member action" }}</p>
    </div>
    <div v-else-if="display.renderer === 'command'" class="approval-command">
      <div><span class="approval-muted">$</span> {{ text("command") }}</div>
      <div v-if="text('cwd')" class="approval-muted">  cwd: {{ text("cwd") }}</div>
    </div>
    <div v-else-if="display.renderer === 'file'" class="approval-panel">
      <div class="approval-panel-header">{{ text("path") ?? request.call.name }}</div>
      <div v-if="edit.length" class="approval-panel-body">
        <div v-for="(line, index) in edit" :key="index" :class="line.sign === '-' ? 'approval-diff-del' : 'approval-diff-add'">{{ line.sign }} {{ line.text }}</div>
      </div>
      <div v-else-if="content !== undefined" class="approval-panel-body">
        <div v-for="(line, index) in content.split('\n')" :key="index" class="approval-code-line"><span class="approval-line-number">{{ index + 1 }}</span>{{ line }}</div>
      </div>
    </div>
    <div v-else-if="display.renderer === 'search' || display.renderer === 'web'" class="approval-panel">
      <div class="approval-panel-header">{{ t("prompt.input") }}</div>
      <div class="approval-panel-body">
        <div v-if="text('pattern')">pattern: {{ text("pattern") }}</div>
        <div v-if="text('query')">query: {{ text("query") }}</div>
        <div v-if="text('url')">url: {{ text("url") }}</div>
        <div v-if="text('path')" class="approval-muted">path: {{ text("path") }}</div>
      </div>
    </div>
    <div v-else class="approval-panel">
      <div class="approval-panel-header is-mono">{{ request.call.name }}</div>
      <pre class="approval-panel-body">{{ JSON.stringify(input, null, 2) }}</pre>
    </div>
    <div v-if="!isMember && display.renderer !== 'generic' && extra.length" class="approval-panel">
      <div class="approval-panel-body approval-muted"><div v-for="line in extra" :key="line.key">{{ line.key }}: {{ line.value }}</div></div>
    </div>

    <p v-if="error" class="prompt-error" role="alert">{{ error }}</p>
    <form v-if="feedback !== undefined" class="prompt-feedback" @submit.prevent="denyWithFeedback">
      <input ref="feedbackField" v-model="feedback" class="ui-field" data-size="md" type="text" :placeholder="t('prompt.feedbackPlaceholder')" :aria-label="t('prompt.feedbackPlaceholder')" @keydown.esc.stop.prevent="feedback = undefined">
      <button type="button" class="ui-button" data-size="md" data-variant="ghost" :disabled="pending" @click="feedback = undefined">{{ t("common.cancel") }}</button>
      <button type="submit" class="ui-button" data-size="md" data-variant="secondary" :disabled="pending">{{ t("prompt.rejectWithFeedback") }}</button>
    </form>
    <div v-else class="approval-options" role="group" :aria-label="t('prompt.approvalOptions')">
      <button type="button" class="ui-button approval-option" data-size="md" data-variant="primary" :aria-label="t('prompt.allowOnce')" :aria-keyshortcuts="keyboard !== false ? 'Enter Y' : undefined" :data-key="keyboard !== false ? 'Enter' : undefined" :disabled="pending || (isMember && (loading || !member))" @click="respond('allow')">{{ t("prompt.allowOnce") }}</button>
      <button v-if="sessionGrant" type="button" class="ui-button approval-option" data-size="md" data-variant="ghost" :disabled="pending" @click="respond('session')">{{ t("prompt.allowSession") }}</button>
      <button v-if="alwaysAllowed" type="button" class="ui-button approval-option" data-size="md" data-variant="ghost" :disabled="pending" @click="respond('always')">{{ t("prompt.allowAlways") }}</button>
      <button type="button" class="ui-button approval-option" data-size="md" data-variant="ghost" :aria-label="t('prompt.reject')" :aria-keyshortcuts="keyboard !== false ? 'Escape N' : undefined" :data-key="keyboard !== false ? 'Esc' : undefined" :disabled="pending" @click="respond('deny')">{{ t("prompt.reject") }}</button>
      <button v-if="!isMember" type="button" class="ui-button approval-option" data-size="md" data-variant="ghost" :disabled="pending" @click="openFeedback">{{ t("prompt.rejectAndSay") }}</button>
      <button v-if="isMember && error && retryable" type="button" class="ui-button approval-option" data-size="md" data-variant="ghost" :disabled="loading" @click="loadMember()">Retry</button>
    </div>
  </article>
</template>

<style scoped>
.approval-options { display: grid; gap: var(--space-1); margin-top: var(--space-4); }
.approval-option { min-width: 0; justify-content: space-between; text-align: left; }
.approval-option[data-key]::before { order: 1; content: attr(data-key); font: var(--text-xs) var(--font-mono); opacity: .82; }
.prompt-feedback { display: flex; gap: var(--space-2); align-items: center; }
.prompt-feedback > .ui-field { min-width: 0; flex: 1; }
</style>
