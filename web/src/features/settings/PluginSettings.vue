<script setup lang="ts">
import { computed, onMounted, ref } from "vue"
import { ChevronRight, Plus, Search, X } from "lucide-vue-next"
import ConfirmDialog from "../../components/ConfirmDialog.vue"
import { useSettingsText } from "../../i18n/settings-general"
import { readPlugins, type PluginEntry } from "../../rpc/general-settings"
import { readAck } from "../../rpc/read"
import { useConnectionStore } from "../../stores/connection"
import { useToastStore } from "../../stores/toast"
import GeneralSettingsStatus from "./GeneralSettingsStatus.vue"
import InstallSourceFields from "./InstallSourceFields.vue"
import PluginRow from "./PluginRow.vue"
import { bindSettingsDirty, messageFrom, reloadSettingsOnReconnect } from "./context"
import { clearSource, idParams, installSource, sourceEdited, sourceName, sourceParams } from "./install-source"
import { pluginActions, shippedCandidate } from "./plugin-actions"

const s = useSettingsText()
const connection = useConnectionStore()
const toast = useToastStore()
const confirm = ref<InstanceType<typeof ConfirmDialog>>()
const plugins = ref<PluginEntry[]>()
const search = ref("")
const busy = ref(false)
const error = ref("")
const installDialog = ref<HTMLDialogElement>()
const source = installSource()
const enable = ref(false)
const installError = ref("")
/** The plugins that ship with Lacus fold away under their heading; a search shows its matches among them. */
const shippedOpen = ref(false)
const dirty = computed(() => sourceEdited(source))
bindSettingsDirty(dirty)

const matches = computed(() => {
  const query = search.value.trim().toLocaleLowerCase()
  return plugins.value?.filter((plugin) => plugin.name.toLocaleLowerCase().includes(query)) ?? []
})
const installed = computed(() => matches.value.filter((plugin) => plugin.candidates.some((candidate) => !shippedCandidate(candidate.id))))
const shipped = computed(() => matches.value.filter((plugin) => plugin.candidates.every((candidate) => shippedCandidate(candidate.id))))
const shippedShown = computed(() => shippedOpen.value || search.value.trim() !== "")
const shippedProblems = computed(() => shipped.value.filter((plugin) => plugin.status === "failed" || plugin.error !== undefined || plugin.refused.length > 0).length)

async function read(): Promise<void> {
  plugins.value = await connection.client.call("plugin.list", {}, readPlugins)
}
async function load(): Promise<void> {
  busy.value = true
  error.value = ""
  try {
    if (!connection.supports("plugin.list")) throw new Error(s('Plugin management is not available on this server.', '此服务器不支持插件管理。'))
    await read()
  } catch (cause) { error.value = messageFrom(cause) }
  finally { busy.value = false }
}
async function run(method: string, params: Record<string, unknown>): Promise<void> {
  if (busy.value) return
  busy.value = true
  error.value = ""
  try {
    await connection.client.call(method, params, readAck, 180_000)
    await read()
  } catch (cause) { error.value = messageFrom(cause) }
  finally { busy.value = false }
}
const actions = pluginActions(s, async (text, options) => await confirm.value?.open(text, options) === true, run)

function openInstall(): void {
  installError.value = ""
  installDialog.value?.showModal()
}
function resetInstall(): void {
  clearSource(source)
  enable.value = false
  installError.value = ""
}
function closeInstall(): void {
  if (busy.value) return
  installDialog.value?.close()
  resetInstall()
}
async function install(): Promise<void> {
  if (busy.value || !source.location.trim()) return
  busy.value = true
  installError.value = ""
  try {
    await connection.client.call("plugin.install", { source: sourceParams(source), ...idParams(source), enable: enable.value }, readAck, 180_000)
  } catch (cause) {
    installError.value = messageFrom(cause)
    busy.value = false
    return
  }
  toast.push({ tone: "success", title: s('Plugin installed', '插件已安装'), description: sourceName(source) })
  installDialog.value?.close()
  resetInstall()
  try { await read() } catch (cause) { error.value = messageFrom(cause) }
  finally { busy.value = false }
}
reloadSettingsOnReconnect(connection, load, dirty)
onMounted(load)
</script>

<template>
  <article class="settings-page">
    <ConfirmDialog ref="confirm" />
    <header>
      <h2 data-route-heading tabindex="-1">{{ s('Plugins', '插件') }}</h2>
      <p>{{ s('Install and manage the plugins that extend Lacus. Locked system plugins stay on.', '安装和管理扩展 Lacus 的插件。锁定的系统插件始终启用。') }}</p>
    </header>
    <GeneralSettingsStatus :busy="busy" :error="error" @reload="load" />
    <div class="settings-list-toolbar">
      <label class="ui-field-wrap">
        <Search aria-hidden="true" />
        <input v-model="search" class="ui-field" type="search" data-size="md" :placeholder="s('Search plugins', '搜索插件')" :aria-label="s('Search plugins', '搜索插件')">
      </label>
      <button class="ui-button" type="button" data-size="md" data-variant="primary" :disabled="busy || !connection.supports('plugin.install')" @click="openInstall"><Plus aria-hidden="true" />{{ s('Install plugin', '安装插件') }}</button>
    </div>
    <template v-if="plugins">
      <h3 class="settings-section-title">{{ s('Installed', '已安装') }}</h3>
      <div v-if="installed.length" class="settings-panel">
        <PluginRow v-for="plugin in installed" :key="plugin.name" :plugin="plugin" :busy="busy" @toggle="actions.toggle(plugin)" @use="(id) => actions.use(plugin, id)" @reload="actions.reload(plugin)" @update="actions.update" @remove="actions.remove" />
      </div>
      <p v-else class="settings-panel settings-empty" role="status">{{ search.trim() ? s('No matching installed plugins.', '没有匹配的已安装插件。') : s('No plugins installed yet.', '还没有安装插件。') }}</p>
      <template v-if="shipped.length">
        <h3 class="settings-section-title">
          <button class="settings-fold" type="button" :aria-expanded="shippedShown" aria-controls="plugins-shipped" :disabled="search.trim() !== ''" @click="shippedOpen = !shippedOpen">
            <ChevronRight class="settings-fold-icon" aria-hidden="true" />{{ s('Built in', '内置') }}
            <span class="ui-badge" data-size="sm">{{ shipped.length }}</span>
            <span v-if="shippedProblems" class="ui-badge" data-size="sm" data-tone="danger">{{ s(`${shippedProblems} failing`, `${shippedProblems} 个异常`) }}</span>
          </button>
        </h3>
        <div v-if="shippedShown" id="plugins-shipped" class="settings-panel">
          <PluginRow v-for="plugin in shipped" :key="plugin.name" :plugin="plugin" :busy="busy" @toggle="actions.toggle(plugin)" @use="(id) => actions.use(plugin, id)" @reload="actions.reload(plugin)" @update="actions.update" @remove="actions.remove" />
        </div>
      </template>
    </template>

    <dialog ref="installDialog" class="ui-dialog" data-size="md" aria-labelledby="plugin-install-title" aria-describedby="plugin-install-note" @cancel.prevent="closeInstall">
      <form class="settings-form" @submit.prevent="install">
        <header class="ui-dialog-header">
          <div>
            <h2 id="plugin-install-title" class="ui-dialog-title">{{ s('Install plugin', '安装插件') }}</h2>
            <p id="plugin-install-note" class="ui-dialog-description">{{ s('Plugins run code and configured commands with your user privileges.', '插件会以你的用户权限运行代码和已配置的命令。') }}</p>
          </div>
          <button class="ui-icon-button ui-dialog-close" type="button" data-variant="close" data-size="sm" :aria-label="s('Close', '关闭')" :disabled="busy" @click="closeInstall"><X aria-hidden="true" /></button>
        </header>
        <fieldset class="settings-fieldset" :disabled="busy">
          <InstallSourceFields :source="source" path-placeholder="/path/to/plugin" git-placeholder="https://github.com/owner/plugin.git" />
          <label class="settings-check"><button type="button" role="switch" class="ui-switch" :aria-checked="enable" @click="enable = !enable" />{{ s('Turn on after installing', '安装后启用') }}</label>
        </fieldset>
        <p v-if="installError" class="ui-banner" data-tone="danger" role="alert">{{ installError }}</p>
        <footer class="ui-dialog-footer">
          <button class="ui-button" type="button" data-variant="secondary" :disabled="busy" @click="closeInstall">{{ s('Cancel', '取消') }}</button>
          <button class="ui-button" type="submit" data-variant="primary" :disabled="busy || !source.location.trim()" :aria-busy="busy">{{ busy ? s('Installing…', '正在安装…') : s('Install', '安装') }}</button>
        </footer>
      </form>
    </dialog>
  </article>
</template>
