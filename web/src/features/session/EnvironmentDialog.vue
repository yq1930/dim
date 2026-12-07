<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, ref, useId, watch } from "vue"
import { useI18n } from "vue-i18n"
import { ChevronRight, Folder, GitBranch, Laptop, Plus, Search, X } from "lucide-vue-next"
import { canChooseWorkspace, chooseWorkspace } from "../../desktop"
import { readMemoryList } from "../../rpc/general-settings"
import { useConnectionStore } from "../../stores/connection"
import { useGitStore } from "../../stores/git"
import { folderName, isAbsolutePath, useSessionsStore, workspaceName } from "../../stores/sessions"

/**
 * New environment, as Claude Code has it: a name and a folder. The name follows the folder until
 * one is typed; the folder shows whether it is a Git repository and the notes memory keeps for it.
 */
const emit = defineEmits<{ created: [cwd: string] }>()
const { t } = useI18n()
const sessions = useSessionsStore()
const connection = useConnectionStore()
const git = useGitStore()
const id = useId()
const dialog = ref<HTMLDialogElement>()
const nameField = ref<HTMLInputElement>()
const adder = ref<HTMLDetailsElement>()
const search = ref<HTMLInputElement>()
const name = ref("")
/** Whether the name was typed, which a folder chosen later must not replace. */
const named = ref(false)
const folder = ref("")
/** What the folder menu's search field holds: a filter for the known folders, or an absolute directory. */
const typed = ref("")
const choosing = ref(false)
const error = ref("")
/** How many notes memory keeps for the folder's project; undefined until known. */
const notes = ref<number>()

const ready = computed(() => name.value.trim() !== "" && folder.value !== "")
const place = computed(() => folder.value === "" ? undefined : git.places[folder.value])
const needle = computed(() => typed.value.trim().toLocaleLowerCase())
const folders = computed(() => sessions.workspaces.filter((workspace) => workspace.cwd !== ""
  && (folderName(workspace.cwd).toLocaleLowerCase().includes(needle.value) || workspace.cwd.toLocaleLowerCase().includes(needle.value))))
const typedPath = computed(() => {
  const path = typed.value.trim()
  return isAbsolutePath(path) && !folders.value.some((workspace) => workspace.cwd === path) ? path : ""
})
/** The names more than one known folder has: those folders show their parent too. */
const repeated = computed(() => {
  const names = sessions.workspaces.filter((workspace) => workspace.cwd !== "").map((workspace) => folderName(workspace.cwd))
  return new Set(names.filter((name, index) => names.indexOf(name) !== index))
})
/** Where no native picker exists, typing the directory is the way to a new folder. */
const searchLabel = computed(() => t(canChooseWorkspace ? "newThread.searchFolders" : "newThread.searchOrPath"))

watch(folder, async (path) => {
  notes.value = undefined
  if (path === "") return
  void git.inspect([path])
  if (!connection.supports("memory.list")) return
  try {
    const list = await connection.client.call("memory.list", { cwd: path }, readMemoryList)
    if (folder.value === path) notes.value = list.project?.entries.length ?? 0
  } catch { /* without the count the card stays hidden */ }
})

async function open(): Promise<void> {
  name.value = ""
  named.value = false
  folder.value = ""
  error.value = ""
  dialog.value?.showModal()
  await nextTick()
  nameField.value?.focus()
}

function close(): void {
  if (adder.value) adder.value.open = false
  dialog.value?.close()
}

/**
 * The name a folder suggests: its environment's own if it is one already, else its last segment,
 * numbered past the names other environments go by.
 */
function suggestName(path: string): string {
  if (sessions.environmentNames[path] !== undefined || sessions.workspaces.some((workspace) => workspace.cwd === path)) return workspaceName(path)
  const base = folderName(path)
  const taken = new Set(sessions.workspaces.filter((workspace) => workspace.cwd !== "").map((workspace) => workspace.name))
  let suggestion = base
  for (let count = 2; taken.has(suggestion); count += 1) suggestion = `${base} ${count}`
  return suggestion
}

/** The last segment of a folder's parent. */
function parentName(path: string): string {
  return folderName(path.replace(/[\\/]+$/, "").replace(/[\\/][^\\/]*$/, "") || "/")
}

function useFolder(path: string): void {
  if (adder.value) adder.value.open = false
  error.value = ""
  folder.value = path
  if (!named.value) name.value = suggestName(path)
}

function removeFolder(): void {
  folder.value = ""
  if (!named.value) name.value = ""
}

function onNameInput(): void {
  named.value = name.value.trim() !== ""
}

function openAdder(): void {
  if (adder.value) adder.value.open = true
}

async function onAdderToggle(): Promise<void> {
  typed.value = ""
  if (adder.value?.open !== true) return
  await nextTick()
  search.value?.focus()
}

/** Escape closes the open folder menu; with it closed, the dialog. */
function dismissAdder(event: KeyboardEvent): void {
  if (adder.value?.open !== true) return
  event.preventDefault()
  event.stopPropagation()
  adder.value.open = false
  adder.value.querySelector("summary")?.focus()
}

/** Enter in the search field takes the typed directory, else the first match. */
function useTyped(): void {
  const path = typedPath.value || folders.value[0]?.cwd
  if (path !== undefined) useFolder(path)
}

async function browse(): Promise<void> {
  if (choosing.value) return
  if (adder.value) adder.value.open = false
  choosing.value = true
  error.value = ""
  try {
    const path = await chooseWorkspace(folder.value)
    if (path !== null) useFolder(path)
  } catch (cause) {
    error.value = cause instanceof Error ? cause.message : String(cause)
  } finally {
    choosing.value = false
  }
}

function create(): void {
  if (!ready.value) return
  const path = folder.value
  sessions.rememberWorkspace(path)
  sessions.nameEnvironment(path, name.value)
  close()
  emit("created", path)
}

onBeforeUnmount(close)
defineExpose({ open })
</script>

<template>
  <dialog ref="dialog" class="ui-dialog environment-dialog" data-size="md" :aria-labelledby="id" @cancel.prevent="close">
    <form @submit.prevent="create">
      <header class="ui-dialog-header">
        <h2 :id="id" class="ui-dialog-title">{{ t("environment.new") }}</h2>
        <button class="ui-icon-button ui-dialog-close" type="button" data-variant="close" data-size="sm" :aria-label="t('common.close')" @click="close"><X aria-hidden="true" /></button>
      </header>
      <div class="environment-form">
        <label class="environment-field">
          <span class="environment-label">{{ t("environment.name") }}</span>
          <span class="ui-field-wrap">
            <Laptop aria-hidden="true" />
            <input ref="nameField" v-model="name" class="ui-field" data-size="md" type="text" maxlength="80" spellcheck="false" autocomplete="off" :placeholder="t('environment.namePlaceholder')" @input="onNameInput">
          </span>
        </label>
        <section class="environment-field" :aria-labelledby="`${id}-folder`">
          <div class="environment-section-head">
            <span :id="`${id}-folder`" class="environment-label">{{ t("environment.folder") }}</span>
            <details v-if="folder === ''" ref="adder" class="composer-popover environment-adder" @toggle="onAdderToggle" @keydown.esc="dismissAdder">
              <summary class="ui-button" data-variant="ghost" data-size="sm">
                <Plus aria-hidden="true" />
                <span>{{ t("environment.add") }}</span>
              </summary>
              <div class="composer-popover-content ui-popover environment-adder-content" role="menu" :aria-label="t('environment.addFolder')">
                <label class="ui-menu-search">
                  <Search aria-hidden="true" />
                  <input ref="search" v-model="typed" type="text" spellcheck="false" autocapitalize="off" :placeholder="searchLabel" :aria-label="searchLabel" @keydown.enter.prevent="useTyped">
                </label>
                <div v-if="typedPath || folders.length || needle" class="environment-adder-list">
                  <button v-if="typedPath" type="button" role="menuitem" class="ui-menu-item" @click="useFolder(typedPath)">
                    <span>{{ t("newThread.usePath", { path: typedPath }) }}</span>
                  </button>
                  <button v-for="workspace in folders" :key="workspace.cwd" type="button" role="menuitem" class="ui-menu-item" :title="workspace.cwd" @click="useFolder(workspace.cwd)">
                    <Folder aria-hidden="true" />
                    <span>{{ folderName(workspace.cwd) }}</span>
                    <span v-if="repeated.has(folderName(workspace.cwd))" class="environment-parent">{{ parentName(workspace.cwd) }}</span>
                  </button>
                  <p v-if="!typedPath && !folders.length" class="menu-empty">{{ t("newThread.noMatch") }}</p>
                </div>
                <template v-if="canChooseWorkspace">
                  <hr class="ui-menu-separator">
                  <button type="button" role="menuitem" class="ui-menu-item" :disabled="choosing" @click="browse">{{ t("newThread.browseWorkspace") }}</button>
                </template>
              </div>
            </details>
          </div>
          <button v-if="folder === ''" type="button" class="environment-empty" :disabled="choosing" @click="openAdder">
            <Folder aria-hidden="true" />
            <span>{{ t("environment.addFolder") }}</span>
          </button>
          <div v-else class="environment-row">
            <Folder aria-hidden="true" />
            <span class="environment-row-title" :title="folder">{{ folderName(folder) }}</span>
            <span v-if="place?.branch" class="environment-row-meta"><GitBranch aria-hidden="true" />{{ place.branch }}</span>
            <span v-else-if="place !== undefined && place.root === undefined" class="environment-row-meta">{{ t("environment.notRepository") }}</span>
            <button type="button" class="ui-icon-button" data-variant="close" data-size="xs" :aria-label="t('environment.removeFolder')" @click="removeFolder"><X aria-hidden="true" /></button>
          </div>
          <p v-if="error" class="ui-banner" data-tone="danger" role="alert">{{ error }}</p>
        </section>
        <RouterLink v-if="folder !== '' && notes" class="environment-row environment-link" :to="{ name: 'settings-memory', query: { cwd: folder } }" @click="close">
          <span class="environment-row-title">{{ t("environment.memory") }}</span>
          <span class="environment-row-meta">{{ t("environment.memoryNotes", { count: notes }, notes) }}</span>
          <ChevronRight aria-hidden="true" />
        </RouterLink>
      </div>
      <footer class="ui-dialog-footer">
        <button type="button" class="ui-button" data-variant="secondary" @click="close">{{ t("common.cancel") }}</button>
        <button type="submit" class="ui-button" data-variant="primary" :disabled="!ready">{{ t("environment.create") }}</button>
      </footer>
    </form>
  </dialog>
</template>

<style scoped>
/* The folder menu may reach past the dialog's edge; a bottom sheet (narrow windows) scrolls instead. */
@media (min-width: 720px) { .environment-dialog { overflow: visible; } }
.environment-form { display: grid; gap: var(--space-4); margin-top: var(--space-4); }
.environment-field { display: grid; min-width: 0; gap: var(--space-2); }
.environment-label { font-size: var(--text-md); font-weight: var(--weight-medium); }
.environment-section-head { display: flex; min-height: var(--control-sm); align-items: center; justify-content: space-between; gap: var(--space-2); }
.environment-adder > summary { list-style: none; }
.environment-adder > summary::-webkit-details-marker { display: none; }
.environment-adder-content { top: calc(100% + var(--space-1)); right: 0; bottom: auto; left: auto; border-radius: var(--radius-xl); padding: var(--space-1) var(--space-2); transform-origin: top right; --popover-enter-y: -4px; }
.environment-adder-list { display: flex; max-height: min(220px, 36dvh); flex-direction: column; gap: 2px; overflow-y: auto; }
.environment-parent { min-width: 0; max-width: 45%; flex: none; overflow: hidden; color: var(--muted-foreground); font-size: var(--text-sm); text-overflow: ellipsis; white-space: nowrap; }
.environment-empty {
  display: flex; min-height: 88px; align-items: center; justify-content: center; gap: var(--space-2);
  border: 1px dashed var(--border-strong); border-radius: var(--radius-lg); background: transparent;
  color: var(--muted-foreground); font: inherit; font-size: var(--text-md); cursor: pointer;
  transition: background-color var(--duration-hover) ease, color var(--duration-hover) ease;
}
.environment-empty:hover:not(:disabled) { background: var(--hover); color: var(--foreground); }
.environment-empty:focus-visible { box-shadow: var(--focus-ring); outline: none; }
.environment-empty > svg { width: 16px; height: 16px; }
.environment-row {
  display: flex; min-width: 0; min-height: 44px; align-items: center; gap: var(--space-2);
  padding: 0 var(--space-2) 0 var(--space-3); border: 1px solid var(--border); border-radius: var(--radius-lg);
}
.environment-row > svg { width: 16px; height: 16px; flex: none; color: var(--muted-foreground); }
.environment-row-title { min-width: 0; flex: 1; overflow: hidden; font-size: var(--text-md); text-overflow: ellipsis; white-space: nowrap; }
.environment-row-meta { display: inline-flex; min-width: 0; align-items: center; gap: var(--space-1); color: var(--muted-foreground); font-size: var(--text-sm); white-space: nowrap; }
.environment-row-meta > svg { width: 13px; height: 13px; flex: none; }
.environment-link { color: inherit; text-decoration: none; transition: background-color var(--duration-hover) ease; }
.environment-link:hover { background: var(--hover); }
.environment-link:focus-visible { box-shadow: var(--focus-ring); outline: none; }
</style>
