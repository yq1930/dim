<script setup lang="ts">
import { computed, ref, watch } from "vue"
import { useI18n } from "vue-i18n"
import { Box, FileDiff, FileText, Folder, GitBranch, Laptop, RefreshCw } from "lucide-vue-next"
import { MAIN_BRANCH, type ContextPartKind, type ContextUsage, type UsageReport, type UsageTotals } from "../../../rpc/protocol"
import { useChatStore } from "../../../stores/chat"
import { useFilesStore } from "../../../stores/files"
import { useGitStore } from "../../../stores/git"
import { useModelsStore } from "../../../stores/models"
import { usePanesStore } from "../../../stores/panes"
import { useSessionsStore, workspaceName } from "../../../stores/sessions"
import { useToastStore } from "../../../stores/toast"
import { cacheHitRatio, formatShare, formatTokens, usageSummary } from "../../session/composer/usage-format"
import { formatTimelineTimestamp } from "../../session/transcript/timeline-time"
import { sessionChanges, workspacePath } from "../changes/session-changes"

/**
 * A Session's details, as Claude Code's session panel: where it works, how its
 * context window is spent and what it has changed.
 */
const props = defineProps<{ sessionId: string }>()
const { t, locale } = useI18n()
const chat = useChatStore()
const files = useFilesStore()
const git = useGitStore()
const models = useModelsStore()
const panes = usePanesStore()
const sessions = useSessionsStore()
const toast = useToastStore()

const view = computed(() => chat.views[props.sessionId])
const summary = computed(() => sessions.byId.get(props.sessionId))
const cwd = computed(() => summary.value?.cwd)
const workspace = computed(() => cwd.value === undefined ? undefined : git.linkedMain(cwd.value) ?? cwd.value)
const place = computed(() => cwd.value === undefined ? undefined : git.places[cwd.value])
const branch = computed(() => place.value?.root === undefined ? undefined : place.value.branch ?? t("git.detached"))
const readable = computed(() => view.value?.methods.includes("session.context.usage") === true)
const compactable = computed(() => view.value?.methods.includes("session.context.compact") === true)
const model = computed(() => {
  const id = summary.value?.model
  return id === undefined ? undefined : { name: models.nameOf(id), provider: models.providers?.find((provider) => provider.providerId === id.providerId)?.name }
})

const usage = ref<ContextUsage>()
const error = ref("")
const loading = ref(false)
const compacting = ref(false)

const reportable = computed(() => view.value?.methods.includes("session.usage.report") === true)
const report = ref<UsageReport>()
const reportError = ref("")
const reportLoading = ref(false)

function message(cause: unknown): string {
  return cause instanceof Error && cause.message ? cause.message : String(cause)
}

async function load(): Promise<void> {
  if (!readable.value || loading.value) return
  loading.value = true
  const sessionId = props.sessionId
  try {
    const reading = await chat.usage(sessionId)
    if (sessionId !== props.sessionId) return
    usage.value = reading
    error.value = ""
  } catch (cause) {
    if (sessionId === props.sessionId) error.value = message(cause)
  } finally {
    loading.value = false
  }
}

watch(() => [props.sessionId, readable.value] as const, () => {
  usage.value = undefined
  error.value = ""
  void load()
}, { immediate: true })
// A run changes the context; read it again once the run ends.
watch(() => view.value?.running, (running, before) => { if (before === true && running === false) void load() })

async function loadReport(): Promise<void> {
  if (!reportable.value || reportLoading.value) return
  reportLoading.value = true
  const sessionId = props.sessionId
  try {
    const reading = await chat.usageReport(sessionId)
    if (sessionId !== props.sessionId) return
    report.value = reading
    reportError.value = ""
  } catch (cause) {
    if (sessionId === props.sessionId) reportError.value = message(cause)
  } finally {
    reportLoading.value = false
  }
}

watch(() => [props.sessionId, reportable.value] as const, () => {
  report.value = undefined
  reportError.value = ""
  void loadReport()
}, { immediate: true })
// A run adds model calls; read the totals again once it ends.
watch(() => view.value?.running, (running, before) => { if (before === true && running === false) void loadReport() })

const usageLines = computed(() => (report.value?.branches ?? []).map((branch) => {
  const line = view.value?.lines.find((item) => item.id === branch.branchId)
  const purpose = line?.purpose.trim() ?? ""
  const label = branch.branchId === MAIN_BRANCH ? t("details.usageMain") : purpose === "" ? branch.branchId : purpose
  return { branchId: branch.branchId, label, totalTokens: branch.totalTokens }
}))

const hit = computed(() => report.value === undefined ? undefined : cacheHitRatio(report.value))

/** The prompt tokens of the calls that reported cache reads, less what they read from cache. */
function missed(totals: UsageTotals): number {
  const read = totals.cacheReadTokens
  return read === undefined ? 0 : Math.max(0, (totals.cachePromptTokens ?? totals.promptTokens) - read)
}

const TURNS_SHOWN = 40
/** `main`'s latest turns, each drawn as the input that missed the cache. */
const turnBars = computed(() => {
  const turns = report.value?.cacheReadTokens === undefined ? [] : report.value.turns.slice(-TURNS_SHOWN)
  const values = turns.map(missed)
  const top = Math.max(0, ...values)
  return {
    top,
    bars: turns.map((turn, index) => ({
      turnId: turn.turnId,
      share: top > 0 ? values[index]! / top : 0,
      label: `${formatTimelineTimestamp(new Date(turn.at), locale.value)}\n${usageSummary(t, turn)}`,
    })),
  }
})
/** The bar the strip's one tab stop sits on; arrows move it, as a toolbar's do. */
const turnFocus = ref<number>()
const turnElements: HTMLElement[] = []
watch(report, () => { turnFocus.value = undefined })
function turnTabIndex(index: number): number {
  return index === (turnFocus.value ?? turnBars.value.bars.length - 1) ? 0 : -1
}
function moveTurn(event: KeyboardEvent, index: number): void {
  const last = turnBars.value.bars.length - 1
  const next = { ArrowLeft: index - 1, ArrowRight: index + 1, Home: 0, End: last }[event.key]
  if (next === undefined || next < 0 || next > last) return
  event.preventDefault()
  turnFocus.value = next
  turnElements[next]?.focus()
}

const COLORS: Record<ContextPartKind, string> = {
  messages: "var(--info)",
  tools: "var(--warning)",
  mcpTools: "var(--success)",
  systemPrompt: "var(--accent-ultra)",
  instructions: "var(--danger)",
  skills: "var(--primary)",
  state: "var(--muted-foreground)",
}
const size = computed(() => usage.value?.contextWindow ?? 0)
const used = computed(() => usage.value?.estimatedInputTokens ?? 0)
const reserve = computed(() => usage.value === undefined ? 0 : Math.max(0, usage.value.contextWindow - usage.value.thresholdTokens))
const free = computed(() => usage.value === undefined ? 0 : Math.max(0, usage.value.thresholdTokens - usage.value.estimatedInputTokens))
const parts = computed(() => [...(usage.value?.parts ?? [])].sort((left, right) => right.tokens - left.tokens))

function share(tokens: number): string {
  if (size.value <= 0) return ""
  const percent = tokens / size.value * 100
  if (percent > 0 && percent < 0.1) return "<0.1%"
  return `${percent.toFixed(1)}%`
}

async function compact(): Promise<void> {
  if (compacting.value) return
  compacting.value = true
  try {
    const result = await chat.compact(props.sessionId)
    toast.push({ tone: result.status === "completed" ? "success" : "info", title: t(result.status === "completed" ? "details.compacted" : "details.compactSkipped") })
    await load()
  } catch (cause) {
    toast.push({ tone: "danger", title: t("details.compactFailed"), description: message(cause) })
  } finally {
    compacting.value = false
  }
}

const changed = computed(() => sessionChanges(view.value?.rows ?? [], cwd.value))
const added = computed(() => changed.value.reduce((total, file) => total + file.added, 0))
const removed = computed(() => changed.value.reduce((total, file) => total + file.removed, 0))
const CHANGED_SHOWN = 5
/** The first changed files, each named with the folder it sits in under the workspace. */
const shownChanges = computed(() => changed.value.slice(0, CHANGED_SHOWN).map((file) => {
  const shown = workspacePath(file.path, cwd.value)
  const cut = shown.lastIndexOf("/")
  return { path: file.path, name: shown.slice(cut + 1), folder: cut > 0 ? shown.slice(0, cut) : "" }
}))

function openFile(path: string): void {
  void files.open(props.sessionId, path, undefined, true).catch((cause: unknown) => {
    toast.push({ tone: "danger", title: t("chat.openFailed"), description: message(cause) })
  })
}
</script>

<template>
  <div class="session-details app-scroll-viewport">
    <section class="details-section" :aria-labelledby="`${sessionId}-environment`">
      <h3 :id="`${sessionId}-environment`">{{ t("details.environment") }}</h3>
      <p v-if="workspace !== undefined" class="details-row" :title="workspace"><Laptop aria-hidden="true" /><span>{{ workspaceName(workspace) }}</span></p>
      <p v-if="cwd" class="details-row" :title="cwd"><Folder aria-hidden="true" /><span class="details-path">{{ cwd }}</span></p>
      <button v-if="branch" type="button" class="details-row details-file" :title="branch" @click="panes.show(sessionId, 'git')"><GitBranch aria-hidden="true" /><span>{{ branch }}</span></button>
      <p v-if="model" class="details-row"><Box aria-hidden="true" /><span>{{ model.name }}</span><small v-if="model.provider">{{ model.provider }}</small></p>
    </section>

    <section v-if="readable" class="details-section" :aria-labelledby="`${sessionId}-context`">
      <header class="details-heading">
        <h3 :id="`${sessionId}-context`">{{ t("details.context") }}</h3>
        <button type="button" class="ui-icon-button" data-variant="ghost" data-size="xs" :disabled="loading" :aria-label="t('details.refresh')" v-tooltip="t('details.refresh')" @click="load"><RefreshCw :class="{ 'is-spinning': loading }" aria-hidden="true" /></button>
      </header>
      <p v-if="error" class="details-note" role="alert">{{ error }}</p>
      <template v-else-if="usage">
        <p class="details-total"><strong>{{ t("details.used", { percent: share(used) }) }}</strong><span>{{ formatTokens(used) }} / {{ formatTokens(size) }}</span></p>
        <div class="context-bar" role="img" :aria-label="t('details.used', { percent: share(used) })">
          <span v-for="part in parts" :key="part.kind" :style="{ width: `${part.tokens / size * 100}%`, background: COLORS[part.kind] }" />
          <span v-if="parts.length === 0" :style="{ width: `${used / size * 100}%`, background: COLORS.messages }" />
        </div>
        <ul class="context-parts" :aria-label="t('details.context')">
          <li v-for="part in parts" :key="part.kind">
            <i :style="{ background: COLORS[part.kind] }" aria-hidden="true" /><span>{{ t(`details.part.${part.kind}`) }}</span><small>{{ formatTokens(part.tokens) }}</small><small>{{ share(part.tokens) }}</small>
          </li>
          <li class="is-quiet context-reserve"><i aria-hidden="true" /><span>{{ t("details.reserve") }}</span><small>{{ formatTokens(reserve) }}</small><small>{{ share(reserve) }}</small></li>
          <li class="is-quiet is-free"><i aria-hidden="true" /><span>{{ t("details.free") }}</span><small>{{ formatTokens(free) }}</small><small>{{ share(free) }}</small></li>
        </ul>
        <footer class="details-compact">
          <span>{{ t("details.untilCompact", { tokens: formatTokens(free) }) }}</span>
          <button v-if="compactable" type="button" class="ui-button" data-variant="secondary" data-size="sm" :disabled="compacting || view?.running === true" @click="compact">{{ t(compacting ? "details.compacting" : "details.compact") }}</button>
        </footer>
      </template>
      <p v-else-if="!loading" class="details-note">{{ t("details.noUsage") }}</p>
    </section>

    <section v-if="reportable" class="details-section" :aria-labelledby="`${sessionId}-usage`">
      <header class="details-heading">
        <h3 :id="`${sessionId}-usage`">{{ t("details.usage") }}</h3>
        <button type="button" class="ui-icon-button" data-variant="ghost" data-size="xs" :disabled="reportLoading" :aria-label="t('details.refresh')" v-tooltip="t('details.refresh')" @click="loadReport"><RefreshCw :class="{ 'is-spinning': reportLoading }" aria-hidden="true" /></button>
      </header>
      <p v-if="reportError" class="details-note" role="alert">{{ reportError }}</p>
      <template v-else-if="report">
        <p class="details-total"><strong>{{ t("details.usageCalls", { calls: report.calls.toLocaleString() }) }}</strong><span>{{ formatTokens(report.totalTokens) }}</span></p>
        <figure v-if="turnBars.bars.length > 1" class="usage-turns">
          <figcaption><span>{{ t("details.usageTurns", { count: turnBars.bars.length }) }}</span><small v-if="turnBars.top > 0">{{ t("details.usageTurnsTop", { tokens: formatTokens(turnBars.top) }) }}</small></figcaption>
          <div class="usage-turn-strip" role="list" :aria-label="t('details.usageTurns', { count: turnBars.bars.length })">
            <span
              v-for="(bar, index) in turnBars.bars"
              :key="bar.turnId"
              :ref="(element) => { if (element) turnElements[index] = element as HTMLElement }"
              class="usage-turn"
              role="listitem"
              :tabindex="turnTabIndex(index)"
              :aria-label="bar.label"
              v-tooltip="bar.label"
              @focus="turnFocus = index"
              @keydown="moveTurn($event, index)"
            ><i v-if="bar.share > 0" :style="{ height: `max(2px, ${bar.share * 100}%)` }" /></span>
          </div>
        </figure>
        <ul class="usage-rows">
          <li><span>{{ t("details.usagePrompt") }}</span><small>{{ formatTokens(report.promptTokens) }}</small></li>
          <li v-if="hit !== undefined" class="is-part"><span>{{ t("details.usageCacheHit") }}</span><small>{{ formatTokens(report.cacheReadTokens ?? 0) }}</small><small>{{ formatShare(hit) }}</small></li>
          <li v-if="hit !== undefined" class="is-part"><span>{{ t("details.usageCacheMiss") }}</span><small>{{ formatTokens(missed(report)) }}</small></li>
          <li v-if="report.cacheWriteTokens !== undefined"><span>{{ t("details.usageCacheWrite") }}</span><small>{{ formatTokens(report.cacheWriteTokens) }}</small></li>
          <li><span>{{ t("details.usageCompletion") }}</span><small>{{ formatTokens(report.completionTokens) }}</small></li>
          <li v-if="report.reasoningTokens !== undefined" class="is-part"><span>{{ t("details.usageThinking") }}</span><small>{{ formatTokens(report.reasoningTokens) }}</small></li>
        </ul>
        <ul v-if="usageLines.length > 1" class="usage-rows usage-lines">
          <li v-for="line in usageLines" :key="line.branchId" :title="line.branchId"><span>{{ line.label }}</span><small>{{ formatTokens(line.totalTokens) }}</small></li>
        </ul>
      </template>
      <p v-else-if="!reportLoading" class="details-note">{{ t("details.usageEmpty") }}</p>
    </section>

    <section v-if="changed.length > 0" class="details-section" :aria-labelledby="`${sessionId}-changes`">
      <header class="details-heading">
        <h3 :id="`${sessionId}-changes`">{{ t("details.changes") }}</h3>
      </header>
      <button type="button" class="details-row details-file details-stat" @click="panes.show(sessionId, 'changes')"><FileDiff aria-hidden="true" /><span class="is-added">+{{ added.toLocaleString() }}</span><span class="is-removed">−{{ removed.toLocaleString() }}</span></button>
      <button v-for="file in shownChanges" :key="file.path" type="button" class="details-row details-file" :title="file.path" @click="openFile(file.path)">
        <FileText aria-hidden="true" /><span>{{ file.name }}</span><small v-if="file.folder">{{ file.folder }}</small>
      </button>
      <button v-if="changed.length > CHANGED_SHOWN" type="button" class="details-more" @click="panes.show(sessionId, 'changes')">{{ t("details.showAll", { count: changed.length }) }}</button>
    </section>
  </div>
</template>

<style scoped>
.session-details { display: flex; min-height: 0; flex-direction: column; overflow-y: auto; padding: 0 var(--space-4) var(--space-6); }
.details-section { display: grid; gap: 2px; padding-block: var(--space-4); }
.details-section + .details-section { border-top: 1px solid var(--border); }
.details-section h3 { margin: 0 0 var(--space-2); font-size: var(--text-md); font-weight: var(--weight-medium); }
.details-heading { display: flex; align-items: center; justify-content: space-between; gap: var(--space-2); }
.details-heading h3 { margin-bottom: var(--space-1); }
.details-row { display: flex; min-width: 0; min-height: var(--control-sm); align-items: center; gap: var(--space-3); margin: 0; padding: 0; color: var(--foreground); font: inherit; font-size: var(--text-md); }
.details-row > svg { width: 16px; height: 16px; flex: none; color: var(--muted-foreground); }
.details-row > span { min-width: 0; flex: none; max-width: 60%; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.details-row > small { min-width: 0; flex: 1; overflow: hidden; color: var(--muted-foreground); font-size: var(--text-xs); text-overflow: ellipsis; white-space: nowrap; }
.details-row > .details-path { max-width: none; flex: 1; color: var(--muted-foreground); font-size: var(--text-sm); }
.details-file { width: 100%; border: 0; border-radius: var(--control-sm-radius); background: transparent; cursor: pointer; text-align: left; }
.details-file:hover { background: var(--hover); }
.details-total { display: flex; align-items: baseline; justify-content: space-between; margin: 0 0 var(--space-2); font-size: var(--text-md); }
.details-total strong { font-weight: var(--weight-medium); }
.details-total span { color: var(--muted-foreground); font-size: var(--text-sm); font-variant-numeric: tabular-nums; }
.context-bar { display: flex; height: 4px; overflow: hidden; border-radius: 3px; background: var(--muted); margin-bottom: var(--space-3); }
.context-bar > span { height: 100%; flex: none; }
.context-bar > span + span { border-left: 1px solid var(--background); }
.context-parts { display: grid; gap: 6px; margin: 0; padding: 0; list-style: none; }
.context-parts li { display: grid; grid-template-columns: 10px minmax(0, 1fr) auto 3.4em; align-items: center; gap: var(--space-2); font-size: var(--text-sm); }
.context-parts i { width: 10px; height: 10px; border-radius: 2px; }
.context-parts li > span { overflow: hidden; color: var(--fg-2); text-overflow: ellipsis; white-space: nowrap; }
.context-parts small { color: var(--muted-foreground); font-size: var(--text-sm); font-variant-numeric: tabular-nums; text-align: right; }
.context-parts .context-reserve { margin-top: var(--space-2); }
.context-parts .is-quiet i { background: var(--border-strong); }
.context-parts .is-free i { background: transparent; box-shadow: inset 0 0 0 1px var(--border-strong); }
.details-compact { display: flex; align-items: center; justify-content: space-between; gap: var(--space-2); margin-top: var(--space-3); color: var(--muted-foreground); font-size: var(--text-sm); }
.details-note { margin: 0; padding: 0 var(--space-1); color: var(--muted-foreground); font-size: var(--text-sm); }
.details-stat { gap: var(--space-2); font-variant-numeric: tabular-nums; }
.is-added { color: var(--success); }
.is-removed { color: var(--danger); }
.details-more { justify-self: start; margin-top: 2px; padding: 4px var(--space-1); border: 0; background: transparent; color: var(--muted-foreground); font-size: var(--text-sm); cursor: pointer; }
.details-more:hover { color: var(--foreground); }
.usage-rows { display: grid; gap: 6px; margin: 0; padding: 0; list-style: none; }
.usage-rows li { display: grid; grid-template-columns: minmax(0, 1fr) auto 3.4em; align-items: center; gap: var(--space-2); font-size: var(--text-sm); }
.usage-rows li > span { overflow: hidden; color: var(--fg-2); text-overflow: ellipsis; white-space: nowrap; }
.usage-rows small { color: var(--muted-foreground); font-size: var(--text-sm); font-variant-numeric: tabular-nums; text-align: right; }
.usage-rows .is-part > span { padding-left: var(--space-3); color: var(--muted-foreground); }
.usage-turns { display: grid; gap: var(--space-1); margin: 0 0 var(--space-3); }
.usage-turns figcaption { display: flex; justify-content: space-between; gap: var(--space-2); color: var(--muted-foreground); font-size: var(--text-xs); }
.usage-turns figcaption small { font-size: inherit; font-variant-numeric: tabular-nums; white-space: nowrap; }
.usage-turn-strip { display: flex; height: 36px; border-bottom: 1px solid var(--border); }
.usage-turn { display: flex; min-width: 0; flex: 1 1 0; align-items: flex-end; justify-content: center; padding-inline: 1px; border-radius: 2px; outline: none; }
.usage-turn > i { width: 100%; max-width: 12px; border-radius: 4px 4px 0 0; background: var(--primary); }
.usage-turn:hover > i, .usage-turn:focus-visible > i { background: color-mix(in srgb, var(--primary) 75%, var(--foreground)); }
.usage-turn:focus-visible { box-shadow: var(--focus-ring); }
.usage-lines { margin-top: var(--space-2); padding-top: 6px; border-top: 1px solid var(--border); }
.usage-lines li > span { color: var(--muted-foreground); }
</style>
