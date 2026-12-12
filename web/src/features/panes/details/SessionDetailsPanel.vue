<script setup lang="ts">
import { computed } from "vue"
import { useI18n } from "vue-i18n"
import { Box, FileDiff, FileText, Folder, GitBranch, Laptop } from "lucide-vue-next"
import { useChatStore } from "../../../stores/chat"
import { useFilesStore } from "../../../stores/files"
import { useGitStore } from "../../../stores/git"
import { useModelsStore } from "../../../stores/models"
import { usePanesStore } from "../../../stores/panes"
import { useSessionsStore, workspaceName } from "../../../stores/sessions"
import { useToastStore } from "../../../stores/toast"
import { sessionChanges, workspacePath } from "../changes/session-changes"

/**
 * A Session's details, as Claude Code's session panel: where it works and what it has changed.
 * What fills its context window opens from the composer's dial, and its model usage from the
 * usage button at the foot of the sidebar.
 */
const props = defineProps<{ sessionId: string }>()
const { t } = useI18n()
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
const model = computed(() => {
  const id = summary.value?.model
  return id === undefined ? undefined : { name: models.nameOf(id), provider: models.providers?.find((provider) => provider.providerId === id.providerId)?.name }
})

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

function message(cause: unknown): string {
  return cause instanceof Error && cause.message ? cause.message : String(cause)
}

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
.details-stat { gap: var(--space-2); font-variant-numeric: tabular-nums; }
.is-added { color: var(--success); }
.is-removed { color: var(--danger); }
.details-more { justify-self: start; margin-top: 2px; padding: 4px var(--space-1); border: 0; background: transparent; color: var(--muted-foreground); font-size: var(--text-sm); cursor: pointer; }
.details-more:hover { color: var(--foreground); }
</style>
