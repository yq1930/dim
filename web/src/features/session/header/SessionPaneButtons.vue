<script setup lang="ts">
import { computed, watch, type Component } from "vue"
import { useI18n } from "vue-i18n"
import { Activity, AppWindow, FileDiff, Files, GitBranch, GitPullRequest, List, ListChecks, PanelRight, SquareTerminal, Users } from "lucide-vue-next"
import RowActionMenu from "../../../components/RowActionMenu.vue"
import { shortcutText, type ShortcutCommand } from "../../../app/shortcuts"
import { MAIN_BRANCH } from "../../../rpc/protocol"
import { useChatStore } from "../../../stores/chat"
import { useConnectionStore } from "../../../stores/connection"
import { useFilesStore } from "../../../stores/files"
import { useGitStore } from "../../../stores/git"
import { usePanesStore, type DetailView } from "../../../stores/panes"
import { useSessionsStore } from "../../../stores/sessions"
import { useUiStore } from "../../../stores/ui"
import { changedFileCount } from "../../panes/changes/session-changes"

type PaneButton = { view: DetailView; icon: Component; label: string; command?: ShortcutCommand; count?: number; tone?: "primary" | "warning" }

const props = defineProps<{ sessionId: string }>()
const { t } = useI18n()
const chat = useChatStore()
const connection = useConnectionStore()
const files = useFilesStore()
const git = useGitStore()
const panes = usePanesStore()
const sessions = useSessionsStore()
const ui = useUiStore()

const view = computed(() => chat.views[props.sessionId])
const layout = computed(() => panes.of(props.sessionId))
const shown = (detail: DetailView) => layout.value.open && layout.value.view === detail
const cwd = computed(() => sessions.byId.get(props.sessionId)?.cwd)
watch(cwd, (path) => { if (path !== undefined) void git.inspect([path]) }, { immediate: true })

const buttons = computed<PaneButton[]>(() => {
  const changed = changedFileCount(view.value?.rows ?? [], cwd.value)
  const hasPlan = view.value?.planning === true || (view.value?.todos.length ?? 0) > 0 || view.value?.rows.some((row) => row.kind === "tool" && row.name === "exit_plan_mode") === true
  const tasks = view.value?.backgroundTasks.filter((task) => !task.finish).length ?? 0
  const members = view.value?.members ?? []
  const working = members.filter((member) => !member.finish).length
  const lines = view.value?.lines.filter((line) => line.id !== MAIN_BRANCH) ?? []
  const linesBusy = lines.some((line) => line.state.kind === "working" || view.value?.approvals.some((request) => request.branchId === line.id))
  return [
    ...(changed > 0 || view.value?.hasOlder || shown("changes") ? [{ view: "changes" as const, icon: FileDiff, label: t("sessionChanges.title"), command: "toggleDiff" as const, ...(changed > 0 ? { count: changed } : {}) }] : []),
    ...(files.readable(props.sessionId) ? [{ view: "files" as const, icon: Files, label: t("files.title"), command: "toggleFiles" as const }] : []),
    { view: "preview", icon: AppWindow, label: t("preview.title"), command: "togglePreview" },
    ...(connection.supports("terminal.open") ? [{ view: "terminal" as const, icon: SquareTerminal, label: t("terminal.title"), command: "toggleTerminal" as const }] : []),
    ...(hasPlan || shown("plan") ? [{ view: "plan" as const, icon: ListChecks, label: t("plan.panel") }] : []),
    { view: "tasks", icon: Activity, label: t("tasks.title"), ...(tasks > 0 ? { count: tasks, tone: "primary" as const } : {}) },
    ...(members.length > 0 || ui.coordinatorSessions.includes(props.sessionId) || shown("members") ? [{ view: "members" as const, icon: Users, label: t("members.title"), ...(working > 0 ? { count: working, tone: "primary" as const } : {}) }] : []),
    ...(git.available && cwd.value !== undefined && git.places[cwd.value]?.root ? [{ view: "git" as const, icon: GitPullRequest, label: t("git.tab") }] : []),
    ...(connection.supports("session.branch_end") ? [{ view: "lines" as const, icon: GitBranch, label: t("lines.title"), ...(lines.length > 0 ? { count: lines.length, ...(linesBusy ? { tone: "warning" as const } : {}) } : {}) }] : []),
  ]
})

function toggle(button: PaneButton): void {
  if (button.view === "lines") panes.toggleLines(props.sessionId)
  else if (button.view === "members" && !shown("members")) panes.openMember(props.sessionId, undefined)
  else panes.toggle(props.sessionId, button.view)
}
</script>

<template>
  <div class="pane-buttons" role="group" :aria-label="t('detail.views')">
    <button type="button" class="ui-icon-button pane-button" data-variant="ghost" data-size="sm" :aria-pressed="shown('details')" :aria-label="t('details.title')" v-tooltip="t('details.title')" @click="panes.toggle(sessionId, 'details')">
      <List aria-hidden="true" />
    </button>
    <RowActionMenu :label="t('detail.views')">
      <template #trigger="{ open, expanded }">
        <button type="button" class="ui-icon-button pane-button" data-variant="ghost" data-size="sm" aria-haspopup="dialog" :aria-expanded="expanded" :aria-label="t('detail.views')" :data-active="layout.open && !shown('details')" v-tooltip="t('detail.views')" @click.stop="open($event.currentTarget as HTMLElement)">
          <PanelRight aria-hidden="true" />
        </button>
      </template>
      <button v-for="button in buttons" :key="button.view" type="button" class="ui-menu-item" :aria-pressed="shown(button.view)" @click="toggle(button)">
        <component :is="button.icon" aria-hidden="true" />
        <span>{{ button.label }}</span>
        <span v-if="button.count !== undefined" class="pane-count" :data-tone="button.tone">{{ button.count }}</span>
        <kbd v-if="button.command && shortcutText(button.command)" class="ui-menu-meta">{{ shortcutText(button.command) }}</kbd>
      </button>
    </RowActionMenu>
  </div>
</template>

<style scoped>
.pane-buttons { display: flex; flex: none; align-items: center; gap: 2px; }
.pane-button { color: var(--muted-foreground); }
.pane-button:hover, .pane-button:is([aria-pressed="true"], [aria-expanded="true"], [data-active="true"]) { color: var(--foreground); }
.pane-button:is([aria-pressed="true"], [aria-expanded="true"], [data-active="true"]) { background: var(--press); }
.ui-menu-item[aria-pressed="true"] { background: var(--hover); }
.pane-count { color: var(--fg-2); font-size: var(--text-xs); font-variant-numeric: tabular-nums; }
.pane-count[data-tone="primary"] { color: var(--primary-ink); }
.pane-count[data-tone="warning"] { color: var(--warning); }
</style>
