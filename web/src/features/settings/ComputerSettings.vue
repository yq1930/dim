<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref } from "vue"
import { useSettingsText } from "../../i18n/settings-general"
import { readComputerSettings, readComputerStatus, type ComputerSettings, type ComputerStatus } from "../../rpc/general-settings"
import { useConnectionStore } from "../../stores/connection"
import GeneralSettingsStatus from "./GeneralSettingsStatus.vue"
import { messageFrom, reloadSettingsOnReconnect } from "./context"

type Permission = "accessibility" | "screenRecording"

const s = useSettingsText()
const connection = useConnectionStore()
const snapshot = ref<ComputerSettings>()
const status = ref<ComputerStatus>()
const busy = ref(false)
const error = ref("")

async function load(): Promise<void> {
  if (busy.value) return
  busy.value = true
  error.value = ""
  try {
    if (!connection.supports("computer.status") || !connection.supports("settings.view")) throw new Error(s("This server has no computer use.", "此服务器不支持电脑操作。"))
    const [next, state] = await Promise.all([
      connection.client.call("settings.view", { source: "computer", scope: "user" }, readComputerSettings),
      connection.client.call("computer.status", {}, readComputerStatus),
    ])
    snapshot.value = next
    status.value = state
  } catch (cause) { error.value = messageFrom(cause) }
  finally { busy.value = false }
}
async function refreshStatus(): Promise<void> {
  if (!status.value) return
  try { status.value = await connection.client.call("computer.status", {}, readComputerStatus) }
  catch (cause) { error.value = messageFrom(cause) }
}
async function write(document: Record<string, unknown>): Promise<void> {
  const current = snapshot.value
  if (!current || busy.value) return
  busy.value = true
  error.value = ""
  try {
    snapshot.value = await connection.client.call("settings.edit", { source: "computer", scope: "user", expectedRevision: current.revision, document, clear: [] }, readComputerSettings)
  } catch (cause) { error.value = messageFrom(cause) }
  finally { busy.value = false }
}
function toggle(): void {
  if (snapshot.value) void write({ ...snapshot.value.document, enabled: !snapshot.value.enabled })
}
function remove(bundleId: string): void {
  if (snapshot.value) void write({ ...snapshot.value.document, apps: snapshot.value.apps.filter((app) => app.bundleId !== bundleId) })
}
async function request(permission: Permission): Promise<void> {
  error.value = ""
  try { status.value = await connection.client.call("computer.request", { permission }, readComputerStatus) }
  catch (cause) { error.value = messageFrom(cause) }
}

const permissions: { id: Permission; label: [string, string] }[] = [
  { id: "accessibility", label: ["Accessibility", "辅助功能"] },
  { id: "screenRecording", label: ["Screen Recording", "屏幕录制"] },
]

reloadSettingsOnReconnect(connection, load)
onMounted(() => {
  void load()
  window.addEventListener("focus", refreshStatus)
})
onBeforeUnmount(() => window.removeEventListener("focus", refreshStatus))
</script>

<template>
  <article class="settings-page">
    <header>
      <h2 data-route-heading tabindex="-1">{{ s('Computer use', '电脑操作') }}</h2>
      <p>{{ s('Lets the agent use the apps on this Mac. It asks you before it controls an app for the first time.', '让 Agent 操作这台 Mac 上的应用。第一次操作某个应用前，会先问你。') }}</p>
    </header>
    <GeneralSettingsStatus :busy="busy" :error="error" @reload="load" />
    <p v-if="status && !status.supported" class="ui-banner" data-tone="warning" role="status">{{ s('Computer use works only on macOS.', '电脑操作只支持 macOS。') }}</p>
    <template v-else-if="snapshot && status">
      <div class="settings-panel">
        <section class="settings-control-line" data-control="switch" aria-labelledby="computer-enabled">
          <div class="settings-control-label"><h3 id="computer-enabled">{{ s('Turn on computer use', '启用电脑操作') }}</h3></div>
          <button type="button" role="switch" class="ui-switch" :aria-checked="snapshot.enabled" aria-labelledby="computer-enabled" :disabled="busy || !connection.supports('settings.edit')" @click="toggle" />
        </section>
      </div>
      <h3 class="settings-section-title">{{ s('macOS permissions', 'macOS 权限') }}</h3>
      <div class="settings-panel">
        <section v-for="permission in permissions" :key="permission.id" class="settings-control-line computer-line" :aria-labelledby="`computer-${permission.id}`">
          <div class="settings-control-label">
            <h4 :id="`computer-${permission.id}`">{{ s(permission.label[0], permission.label[1]) }}</h4>
            <p>{{ status[permission.id] ? s('Allowed', '已允许') : s('Not allowed', '未允许') }}</p>
          </div>
          <button v-if="!status[permission.id]" type="button" class="ui-button" data-size="md" data-variant="secondary" :disabled="!connection.supports('computer.request')" @click="request(permission.id)">{{ s('Allow in System Settings', '去系统设置允许') }}</button>
        </section>
      </div>
      <h3 class="settings-section-title">{{ s('Allowed apps', '已允许的应用') }}</h3>
      <div class="settings-panel">
        <p v-if="snapshot.apps.length === 0" class="settings-empty" role="status">{{ s('None yet', '还没有') }}</p>
        <section v-for="app in snapshot.apps" :key="app.bundleId" class="settings-control-line computer-line">
          <div class="settings-control-label">
            <h4>{{ app.name || app.bundleId }}</h4>
            <p>{{ app.bundleId }}</p>
          </div>
          <button type="button" class="ui-button" data-size="md" data-variant="ghost" :disabled="busy || !connection.supports('settings.edit')" @click="remove(app.bundleId)">{{ s('Remove', '移除') }}</button>
        </section>
      </div>
    </template>
  </article>
</template>

<style scoped>
.computer-line { grid-template-columns: minmax(0, 1fr) auto; }
</style>
