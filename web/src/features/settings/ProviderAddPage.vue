<script setup lang="ts">
import { computed, ref } from "vue"
import { useRoute, useRouter } from "vue-router"
import { useI18n } from "vue-i18n"
import { ChevronRight, Plus, Search } from "lucide-vue-next"
import { settingsMessages } from "../../i18n/settings"
import type { ManagementProvider } from "../../rpc/management"
import { useConnectionStore } from "../../stores/connection"
import ProviderConnectionForm from "./ProviderConnectionForm.vue"
import SettingsSubpageHeader from "./SettingsSubpageHeader.vue"
import { bindSettingsDirty } from "./context"
import { configured, isAccount, matchesProvider, useProviderManagement } from "./providers"

const { t } = useI18n({ messages: settingsMessages })
const route = useRoute()
const router = useRouter()
const connection = useConnectionStore()
const custom = route.name === "settings-provider-custom"
const search = ref("")
const dirty = ref(false)
bindSettingsDirty(dirty)
const { view, loading, error, load } = useProviderManagement(undefined, dirty)
const available = computed(() => (view.value?.providers ?? []).filter((provider) => !isAccount(provider) && !configured(provider) && matchesProvider(provider, search.value)))
async function saved(provider: ManagementProvider): Promise<void> {
  dirty.value = false
  await router.replace({ name: "settings-provider-detail", params: { providerId: provider.providerId } })
}
</script>

<template>
  <article class="settings-page">
    <SettingsSubpageHeader :title="t(custom ? 'custom' : 'add')" :back="{ name: custom ? 'settings-provider-new' : 'settings-providers' }" />
    <p v-if="connection.phase === 'reconnecting'" class="ui-banner settings-banner" role="status">{{ t("page.reconnecting") }}</p>
    <p v-if="error" class="ui-banner settings-banner" data-tone="danger" role="alert">{{ error }} <button class="ui-button" data-variant="ghost" :disabled="loading || connection.phase !== 'connected'" @click="load">{{ t("retry") }}</button></p>
    <p v-if="loading && !view" class="ui-banner settings-banner" role="status">{{ t("loading") }}</p>
    <ProviderConnectionForm v-if="custom && view" v-model:dirty="dirty" :drivers="view.drivers" @saved="saved" />
    <template v-else-if="view">
      <div class="settings-list-toolbar">
        <label class="ui-field-wrap"><Search aria-hidden="true" /><input v-model="search" class="ui-field" type="search" :placeholder="t('search')" :aria-label="t('search')" /></label>
        <button class="ui-button" data-variant="secondary" type="button" @click="router.push({ name: 'settings-provider-custom' })"><Plus aria-hidden="true" />{{ t("custom") }}</button>
      </div>
      <div class="settings-panel settings-list">
        <button v-for="provider in available" :key="provider.providerId" type="button" class="settings-row" @click="router.push({ name: 'settings-provider-detail', params: { providerId: provider.providerId } })"><span class="settings-row-main"><strong>{{ provider.displayName }}</strong><small>{{ provider.connection?.driverKind ?? 'OAuth' }}</small></span><ChevronRight :size="16" aria-hidden="true" /></button>
        <p v-if="!available.length" class="settings-empty" role="status">{{ t("noResults") }}</p>
      </div>
    </template>
  </article>
</template>
