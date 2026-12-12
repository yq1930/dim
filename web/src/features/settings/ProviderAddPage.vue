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
const MEDIA_KINDS = { image: ["image.generate", "image.edit"], video: ["video.generate"], speech: ["speech.synthesize", "speech.transcribe", "realtime.voice"], music: ["music.generate"] }
/** The media operations of a provider whose every model serves only those; empty for a provider that has a model to chat with. */
function mediaOnly(provider: ManagementProvider): string[] {
  const models = provider.models ?? []
  if (models.length === 0 || models.some((entry) => entry.mediaOperations.length === 0)) return []
  return models.flatMap((entry) => entry.mediaOperations)
}
/** Services with only image, video, voice or music models fold under their own heading, after the providers to chat with. */
const chat = computed(() => available.value.filter((provider) => mediaOnly(provider).length === 0))
const media = computed(() => available.value.flatMap((provider) => {
  const operations = mediaOnly(provider)
  if (operations.length === 0) return []
  const kinds = Object.entries(MEDIA_KINDS).filter(([, served]) => served.some((operation) => operations.includes(operation))).map(([kind]) => t(`mediaKind.${kind}`))
  return [{ provider, kinds: kinds.join(" · ") }]
}))
const mediaOpen = ref(false)
const mediaShown = computed(() => mediaOpen.value || search.value.trim() !== "")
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
      <div v-if="chat.length || !media.length" class="settings-panel settings-list">
        <button v-for="provider in chat" :key="provider.providerId" type="button" class="settings-row" @click="router.push({ name: 'settings-provider-detail', params: { providerId: provider.providerId } })"><span class="settings-row-main"><strong>{{ provider.displayName }}</strong><small>{{ provider.connection?.driverKind ?? 'OAuth' }}</small></span><ChevronRight :size="16" aria-hidden="true" /></button>
        <p v-if="!available.length" class="settings-empty" role="status">{{ t("noResults") }}</p>
      </div>
      <template v-if="media.length">
        <h3 class="settings-section-title">
          <button class="settings-fold" type="button" :aria-expanded="mediaShown" aria-controls="providers-media" :disabled="search.trim() !== ''" @click="mediaOpen = !mediaOpen">
            <ChevronRight class="settings-fold-icon" aria-hidden="true" />{{ t("mediaProviders") }}
            <span class="ui-badge" data-size="sm">{{ media.length }}</span>
          </button>
        </h3>
        <div v-if="mediaShown" id="providers-media" class="provider-media">
          <p class="ui-field-hint">{{ t("mediaProvidersNote") }}</p>
          <div class="settings-panel settings-list">
            <button v-for="{ provider, kinds } in media" :key="provider.providerId" type="button" class="settings-row" @click="router.push({ name: 'settings-provider-detail', params: { providerId: provider.providerId } })"><span class="settings-row-main"><strong>{{ provider.displayName }}</strong><small>{{ kinds }}</small></span><ChevronRight :size="16" aria-hidden="true" /></button>
          </div>
        </div>
      </template>
    </template>
  </article>
</template>

<style scoped>
.provider-media { display: grid; gap: var(--space-2); }
.provider-media > .ui-field-hint { margin: 0; padding-inline: var(--space-1); }
</style>
