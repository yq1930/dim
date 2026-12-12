<script setup lang="ts">
import { computed, onMounted, ref, watch } from "vue"
import ConfirmDialog from "../../components/ConfirmDialog.vue"
import { useSettingsText } from "../../i18n/settings-general"
import { readWebSearchSettings, type WebSearchSettings } from "../../rpc/general-settings"
import { useConnectionStore } from "../../stores/connection"
import GeneralSettingsStatus from "./GeneralSettingsStatus.vue"
import { bindSettingsDirty, messageFrom, reloadSettingsOnReconnect } from "./context"

const ACCOUNT = "dim-oauth"
const services = [
  { kind: "deepseek", label: "DeepSeek", endpoint: "https://api.deepseek.com/v1/tools/search" },
  { kind: "tavily", label: "Tavily", endpoint: "https://api.tavily.com/search" },
  { kind: "brave", label: "Brave Search", endpoint: "https://api.search.brave.com/res/v1/web/search" },
]

const s = useSettingsText()
const connection = useConnectionStore()
const confirm = ref<InstanceType<typeof ConfirmDialog>>()
const snapshot = ref<WebSearchSettings>()
const kind = ref(ACCOUNT)
const apiKey = ref("")
const endpoint = ref("")
const proxy = ref("")
const clearProxy = ref(false)
const busy = ref(false)
const error = ref("")
const saved = ref(false)

const storedKind = computed(() => snapshot.value?.kind ?? ACCOUNT)
const usesKey = computed(() => kind.value !== ACCOUNT)
const keepsKey = computed(() => kind.value === storedKind.value && snapshot.value?.keySet === true)
const defaultEndpoint = computed(() => services.find((service) => service.kind === kind.value)?.endpoint ?? "")
const dirty = computed(() => snapshot.value !== undefined && (
  kind.value !== storedKind.value || apiKey.value !== "" || endpoint.value.trim() !== snapshot.value.endpoint || proxy.value.trim() !== "" || clearProxy.value
))
const problem = computed(() => {
  if (usesKey.value && apiKey.value === "" && !keepsKey.value) return s("Enter the service's API key.", "请填写该服务的 API Key。")
  for (const url of [usesKey.value ? endpoint.value.trim() : "", proxy.value.trim()]) {
    if (url !== "" && !URL.canParse(url)) return s("Enter a complete URL, including http:// or https://.", "请填写完整的网址，包含 http:// 或 https://。")
  }
  return ""
})
bindSettingsDirty(dirty)
watch(kind, (next) => {
  apiKey.value = ""
  endpoint.value = next === storedKind.value ? snapshot.value?.endpoint ?? "" : ""
})

function apply(next: WebSearchSettings): void {
  snapshot.value = next
  kind.value = next.kind ?? ACCOUNT
  apiKey.value = ""
  endpoint.value = next.endpoint
  proxy.value = ""
  clearProxy.value = false
}
async function load(): Promise<void> {
  if (busy.value) return
  if (dirty.value && !await confirm.value?.open(s("Discard unsaved search settings?", "放弃未保存的搜索设置？"), { confirmLabel: s("Discard", "放弃") })) return
  busy.value = true
  error.value = ""
  saved.value = false
  try {
    if (!connection.supports("settings.view")) throw new Error(s("This server cannot change search settings.", "此服务器不支持修改搜索设置。"))
    apply(await connection.client.call("settings.view", { source: "web", scope: "user" }, readWebSearchSettings))
  } catch (cause) { error.value = messageFrom(cause) }
  finally { busy.value = false }
}
async function save(): Promise<void> {
  const current = snapshot.value
  if (!current || !dirty.value || problem.value !== "" || busy.value) return
  busy.value = true
  error.value = ""
  saved.value = false
  try {
    const { searchService: _service, ...kept } = current.document
    const url = endpoint.value.trim()
    const typedProxy = proxy.value.trim()
    const document = {
      ...kept,
      ...(usesKey.value ? { searchService: { kind: kind.value, ...(apiKey.value === "" ? {} : { apiKey: apiKey.value }), ...(url === "" ? {} : { endpoint: url }) } } : {}),
      ...(typedProxy === "" ? {} : { proxy: typedProxy }),
    }
    const clear = clearProxy.value && typedProxy === "" ? ["/proxy"] : []
    apply(await connection.client.call("settings.edit", { source: "web", scope: "user", expectedRevision: current.revision, document, clear }, readWebSearchSettings))
    saved.value = true
  } catch (cause) { error.value = messageFrom(cause) }
  finally { busy.value = false }
}
reloadSettingsOnReconnect(connection, load, dirty)
onMounted(load)
</script>

<template>
  <article class="settings-page">
    <ConfirmDialog ref="confirm" />
    <header>
      <h2 data-route-heading tabindex="-1">{{ s('Web search', '网络搜索') }}</h2>
      <p>{{ s('Choose the service the agent searches the web with.', '选择 Agent 联网搜索时使用的服务。') }}</p>
    </header>
    <GeneralSettingsStatus :busy="busy" :error="error" :saved="saved && !dirty" @reload="load" />
    <form v-if="snapshot" class="settings-form" @submit.prevent="save">
      <fieldset class="settings-fieldset" :disabled="busy || !connection.supports('settings.update')">
        <div class="settings-panel">
          <section class="settings-control-line" aria-labelledby="web-search-service">
            <div class="settings-control-label"><h3 id="web-search-service">{{ s('Search service', '搜索服务') }}</h3></div>
            <select v-model="kind" class="ui-field" data-size="md" aria-labelledby="web-search-service">
              <option :value="ACCOUNT">{{ s('Lacus account', 'Lacus 账号') }}</option>
              <option v-for="service in services" :key="service.kind" :value="service.kind">{{ service.label }}</option>
              <option v-if="storedKind !== ACCOUNT && !services.some((service) => service.kind === storedKind)" :value="storedKind">{{ storedKind }}</option>
            </select>
          </section>
          <template v-if="usesKey">
            <section class="settings-control-line" aria-labelledby="web-search-key">
              <div class="settings-control-label">
                <h3 id="web-search-key">API Key</h3>
                <p v-if="keepsKey" id="web-search-key-note">{{ s('Saved. Leave empty to keep it.', '已保存，留空则保持不变。') }}</p>
              </div>
              <input v-model="apiKey" class="ui-field" data-size="md" type="password" autocomplete="new-password" spellcheck="false" aria-labelledby="web-search-key" :aria-describedby="keepsKey ? 'web-search-key-note' : undefined" :placeholder="keepsKey ? '••••••••' : ''">
            </section>
            <section class="settings-control-line" aria-labelledby="web-search-endpoint">
              <div class="settings-control-label"><h3 id="web-search-endpoint">{{ s('Endpoint', '接口地址') }}</h3></div>
              <input v-model="endpoint" class="ui-field" data-size="md" type="url" spellcheck="false" aria-labelledby="web-search-endpoint" :placeholder="defaultEndpoint">
            </section>
          </template>
          <section class="settings-control-line" aria-labelledby="web-search-proxy">
            <div class="settings-control-label">
              <h3 id="web-search-proxy">{{ s('Proxy', '代理') }}</h3>
              <p v-if="snapshot.proxySet && !clearProxy" id="web-search-proxy-note">{{ s('Saved. Leave empty to keep it.', '已保存，留空则保持不变。') }}</p>
            </div>
            <input v-model="proxy" class="ui-field" data-size="md" type="url" spellcheck="false" aria-labelledby="web-search-proxy" :aria-describedby="snapshot.proxySet && !clearProxy ? 'web-search-proxy-note' : undefined" :placeholder="snapshot.proxySet && !clearProxy ? '••••••••' : 'http://127.0.0.1:7890'">
          </section>
          <section v-if="snapshot.proxySet" class="settings-control-line" data-control="switch" aria-labelledby="web-search-clear-proxy">
            <div class="settings-control-label"><h3 id="web-search-clear-proxy">{{ s('Remove the saved proxy', '删除已保存的代理') }}</h3></div>
            <button type="button" role="switch" class="ui-switch" :aria-checked="clearProxy" aria-labelledby="web-search-clear-proxy" @click="clearProxy = !clearProxy" />
          </section>
        </div>
      </fieldset>
      <p v-if="dirty && problem" class="ui-banner" data-tone="warning" role="alert">{{ problem }}</p>
      <footer class="settings-actions settings-savebar">
        <button class="ui-button" type="submit" data-size="md" data-variant="primary" :disabled="busy || !dirty || problem !== ''">{{ s('Save', '保存') }}</button>
      </footer>
    </form>
  </article>
</template>
