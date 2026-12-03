<script setup lang="ts">
import { computed, ref } from "vue"
import { RouterLink } from "vue-router"
import { useI18n } from "vue-i18n"
import { AppWindow, Archive, Circle, CircleDot, Columns2, Copy, FolderInput, FolderOutput, LoaderCircle, Pencil, Pin, PinOff, Trash2, TriangleAlert } from "lucide-vue-next"
import { useConnectionStore } from "../../stores/connection"
import { useGitStore } from "../../stores/git"
import { useUiStore } from "../../stores/ui"
import type { SessionSummary } from "../../rpc/protocol"
import RowActionMenu from "../../components/RowActionMenu.vue"
import { useSessionState } from "./session-state"
import type { SessionAction } from "./session-actions"
import { canChooseWorkspace as inDesktopShell, soloWindow } from "../../desktop"

/**
 * A Session in the sidebar: as in Claude Code desktop, its title (and `workspace` where the list
 * mixes workspaces), a warning triangle while it waits on the operator, a spinner while it runs and
 * a dot while it has news, then what can be done with it, which a right click on the row opens too.
 */
const props = defineProps<{ session: SessionSummary; workspace?: string; activeSessionId?: string; busy?: boolean }>()
const emit = defineEmits<{ navigate: []; action: [kind: SessionAction, session: SessionSummary]; copy: [path: string] }>()
const { t } = useI18n()
const connection = useConnectionStore()
const ui = useUiStore()
const stateOf = useSessionState()
const menu = ref<InstanceType<typeof RowActionMenu>>()
const state = computed(() => stateOf(props.session))
const name = computed(() => props.session.title ?? props.session.preview ?? t("sidebar.untitled"))
const pinned = computed(() => ui.pinnedSessions.includes(props.session.sessionId))
const unread = computed(() => ui.unread.includes(props.session.sessionId))
const grouped = computed(() => ui.sessionGroupOf(props.session.sessionId) !== undefined)
const git = useGitStore()
/** A Session in a linked worktree sits under its main repository, marked with the worktree's branch. */
const branch = computed(() => git.linkedMain(props.session.cwd) === undefined ? undefined : git.places[props.session.cwd]?.branch)
</script>

<template>
  <li class="session-row" @contextmenu.prevent="menu?.open($event)">
    <RouterLink
      class="session-open"
      :to="{ name: 'chat-session', params: { sessionId: session.sessionId } }"
      :data-open="session.sessionId === activeSessionId ? 'true' : undefined"
      :aria-current="session.sessionId === activeSessionId ? 'page' : undefined"
      :title="session.title ?? session.preview"
      @click="emit('navigate')"
    >
      <strong>{{ name }}<span v-if="branch" class="session-branch">{{ branch }}</span><span v-if="workspace" class="session-workspace">{{ workspace }}</span><span v-if="state !== 'idle'" class="sr-only">, {{ t(`sidebar.state.${state}`) }}</span></strong>
      <span class="session-state" aria-hidden="true">
        <LoaderCircle v-if="state === 'running'" class="is-spinning" :size="13" />
        <TriangleAlert v-else-if="state === 'waiting'" class="session-warn" :size="13" />
        <span v-else-if="state === 'unread'" class="status-dot" data-state="unread" />
      </span>
    </RouterLink>
    <span class="session-actions"><RowActionMenu ref="menu" :label="t('sidebar.sessionActions', { name })">
      <button type="button" class="ui-menu-item" @click="ui.togglePinned(session.sessionId)"><PinOff v-if="pinned" aria-hidden="true" /><Pin v-else aria-hidden="true" />{{ t(pinned ? "sidebar.unpin" : "sidebar.pin") }}</button>
      <button type="button" class="ui-menu-item" @click="emit('action', 'group', session)"><FolderInput aria-hidden="true" />{{ t("sidebar.moveToGroup") }}</button>
      <button v-if="grouped" type="button" class="ui-menu-item" @click="ui.moveToSessionGroup(session.sessionId, undefined)"><FolderOutput aria-hidden="true" />{{ t("sidebar.removeFromGroup") }}</button>
      <button v-if="connection.supports('session.methods')" type="button" class="ui-menu-item" :disabled="busy || connection.phase !== 'connected'" @click="emit('action', 'rename', session)"><Pencil aria-hidden="true" />{{ t("sidebar.rename") }}</button>
      <button v-if="connection.supports('session.archive')" type="button" class="ui-menu-item" :disabled="busy || session.running || connection.phase !== 'connected'" @click="emit('action', 'archive', session)"><Archive aria-hidden="true" />{{ t("sidebar.archive") }}</button>
      <button v-if="session.sessionId !== activeSessionId" type="button" class="ui-menu-item" @click="ui.setUnread(session.sessionId, !unread)"><Circle v-if="unread" aria-hidden="true" /><CircleDot v-else aria-hidden="true" />{{ t(unread ? "sidebar.markRead" : "sidebar.markUnread") }}</button>
      <button v-if="ui.splitAvailable && activeSessionId !== undefined && session.sessionId !== activeSessionId" type="button" class="ui-menu-item" @click="ui.openSplit(session.sessionId)"><Columns2 aria-hidden="true" />{{ t("split.open") }}</button>
      <button v-if="inDesktopShell && !soloWindow" type="button" class="ui-menu-item" @click="emit('action', 'window', session)"><AppWindow aria-hidden="true" />{{ t("session.openWindow") }}</button>
      <button type="button" class="ui-menu-item" @click="emit('copy', session.cwd)"><Copy aria-hidden="true" />{{ t("workspace.copyPath") }}</button>
      <button v-if="connection.supports('session.delete')" type="button" class="ui-menu-item" data-tone="danger" :disabled="busy || session.running || connection.phase !== 'connected'" @click="emit('action', 'delete', session)"><Trash2 aria-hidden="true" />{{ t("sidebar.delete") }}</button>
    </RowActionMenu></span>
  </li>
</template>

<style scoped>
.session-row { display: flex; align-items: center; gap: 2px; }
.session-row .session-open { flex: 1; min-width: 0; }
.session-branch { margin-left: 6px; color: var(--muted-foreground); font-family: var(--font-mono); font-size: var(--text-2xs); font-weight: var(--weight-regular); }
.session-workspace { margin-left: 6px; color: var(--muted-foreground); font-size: var(--text-xs); font-weight: var(--weight-regular); }
.session-state { display: grid; width: 14px; height: 14px; flex: none; place-items: center; color: var(--muted-foreground); }
.session-warn { color: var(--warning); }
.session-actions { flex: none; opacity: 0; transition: opacity var(--duration-hover) ease; }
.session-row:is(:hover, :focus-within) .session-actions,
.session-row:has(.session-open[data-open="true"]) .session-actions { opacity: 1; }
@media (hover: none) {
  .session-actions { opacity: 1; }
}
</style>
