<script setup lang="ts">
import { computed, onMounted } from "vue"
import { useRouter, type RouteLocationRaw } from "vue-router"
import { useI18n } from "vue-i18n"
import { Archive, ChevronDown, Keyboard, Settings, UserRound } from "lucide-vue-next"
import RowActionMenu from "../../components/RowActionMenu.vue"
import BrandMark from "../../components/BrandMark.vue"
import { settingsMessages } from "../../i18n/settings"
import { useAccountStore } from "../../stores/account"
import { useConnectionStore } from "../../stores/connection"
import { useUiStore } from "../../stores/ui"
import { reloadSettingsOnReconnect } from "../settings/context"

/** The sidebar's account chip, as Claude Code desktop's: who is signed in and on what plan, and what opens from there. */
const emit = defineEmits<{ navigate: [] }>()
const { t } = useI18n()
const { t: settingsText } = useI18n({ messages: settingsMessages })
const router = useRouter()
const account = useAccountStore()
const connection = useConnectionStore()
const ui = useUiStore()
const label = computed(() => account.name === undefined ? t("sidebar.signIn") : account.plan === undefined ? account.name : `${account.name} · ${account.plan}`)

async function go(to: RouteLocationRaw): Promise<void> {
  await router.push(to)
  emit("navigate")
}

reloadSettingsOnReconnect(connection, account.refresh)
onMounted(() => { void account.refresh() })
</script>

<template>
  <RowActionMenu :label="t('sidebar.account')">
    <template #trigger="{ open, expanded }">
      <button type="button" class="account-chip" aria-haspopup="dialog" :aria-expanded="expanded" @click.stop="open($event.currentTarget as HTMLElement)">
        <BrandMark class="account-avatar" aria-hidden="true" />
        <span class="account-name">{{ label }}</span>
        <ChevronDown aria-hidden="true" />
      </button>
    </template>
    <button type="button" class="ui-menu-item" @click="go({ name: 'settings-account' })"><UserRound aria-hidden="true" />{{ settingsText('account') }}</button>
    <button v-if="connection.supports('session.archive')" type="button" class="ui-menu-item" @click="go({ name: 'settings-archived' })"><Archive aria-hidden="true" />{{ settingsText('archived') }}</button>
    <hr class="ui-menu-separator">
    <button type="button" class="ui-menu-item" @click="ui.shortcutsOpen = true"><Keyboard aria-hidden="true" />{{ t("shortcuts.title") }}</button>
    <button type="button" class="ui-menu-item" @click="go('/settings')"><Settings aria-hidden="true" />{{ settingsText('settings') }}</button>
  </RowActionMenu>
</template>

<style scoped>
.account-chip { display: flex; width: 100%; min-width: 0; height: var(--control-md); align-items: center; gap: var(--space-2); padding: 0 var(--space-2); border: 0; border-radius: var(--control-md-radius); background: transparent; color: inherit; font: inherit; font-size: var(--text-base); text-align: left; cursor: pointer; }
.account-chip:is(:hover, [aria-expanded="true"]) { background: var(--hover); }
.account-avatar { width: 18px; height: 18px; flex: none; border-radius: 50%; }
.account-name { min-width: 0; flex: 1; overflow: hidden; font-weight: var(--weight-medium); text-overflow: ellipsis; white-space: nowrap; }
.account-chip > svg { width: 14px; height: 14px; flex: none; color: var(--muted-foreground); }
</style>
