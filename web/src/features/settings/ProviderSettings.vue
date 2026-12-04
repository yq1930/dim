<script setup lang="ts">
import { computed, ref } from "vue"
import { useRouter } from "vue-router"
import { useI18n } from "vue-i18n"
import { ChevronRight, Plus, Search } from "lucide-vue-next"
import { settingsMessages } from "../../i18n/settings"
import { useConnectionStore } from "../../stores/connection"
import { configured, isAccount, matchesProvider, useProviderManagement } from "./providers"

const { t } = useI18n({ messages: settingsMessages })
const router = useRouter()
const connection = useConnectionStore()
const search = ref("")
const { view, loading, error, load } = useProviderManagement()
const providers = computed(() => (view.value?.providers ?? []).filter((provider) => !isAccount(provider) && configured(provider) && matchesProvider(provider, search.value)))
</script>

<template>
  <article class="settings-page">
    <header><h2 data-route-heading tabindex="-1">{{ t("providers") }}</h2><p>{{ t("providerDescription") }}</p></header>
    <p v-if="error" class="ui-banner settings-banner" data-tone="danger" role="alert">{{ error }} <button class="ui-button" data-variant="ghost" :disabled="loading || connection.phase !== 'connected'" @click="load">{{ t("retry") }}</button></p>
    <p v-for="failure in view?.errors" :key="failure.providerId" class="ui-banner settings-banner" data-tone="warning">{{ failure.providerId }}: {{ failure.message }}</p>
    <div class="settings-list-toolbar">
      <label class="ui-field-wrap"><Search aria-hidden="true" /><input v-model="search" class="ui-field" type="search" :placeholder="t('search')" :aria-label="t('search')" /></label>
      <button class="ui-button" data-variant="primary" :disabled="loading || connection.phase !== 'connected'" @click="router.push({ name: 'settings-provider-new' })"><Plus aria-hidden="true" />{{ t("add") }}</button>
    </div>
    <p v-if="loading && !view" class="ui-banner" role="status">{{ t("loading") }}</p>
    <div v-if="view" class="settings-panel settings-list">
      <button v-for="provider in providers" :key="provider.providerId" type="button" class="settings-row" @click="router.push({ name: 'settings-provider-detail', params: { providerId: provider.providerId } })">
        <span class="settings-status" :data-connected="provider.enabled !== false" aria-hidden="true" /><span class="settings-row-main"><strong>{{ provider.displayName }} <span v-if="provider.account" class="ui-badge">OAuth</span></strong><small>{{ provider.connection?.driverKind ?? provider.providerId }}</small></span><span class="settings-meta">{{ provider.enabled === false ? t("disabled") : t("connected") }} · {{ provider.models?.length ?? 0 }} {{ t("models") }}</span><ChevronRight :size="16" aria-hidden="true" />
      </button>
      <p v-if="!providers.length" class="settings-empty" role="status">{{ t(search.trim() ? 'noResults' : 'noProviders') }}</p>
    </div>
  </article>
</template>
