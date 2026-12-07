<script setup lang="ts">
import { computed, nextTick, ref, watch } from "vue"
import { useI18n } from "vue-i18n"
import { Menu } from "lucide-vue-next"
import type { SessionStats } from "../../rpc/protocol"
import { readSessionStats } from "../../rpc/read"
import { useAccountStore } from "../../stores/account"
import { useConnectionStore } from "../../stores/connection"
import { useUiStore } from "../../stores/ui"
import { compactNumber, cumulative, summarize, weekly } from "./stats"
import UsageBars from "./UsageBars.vue"
import UsageCalendar from "./UsageCalendar.vue"
import UsageCumulative from "./UsageCumulative.vue"

type View = "daily" | "weekly" | "cumulative"

/** This machine's model usage, read from its Session store: totals, streaks and a year of activity. */
const { t, locale } = useI18n()
const connection = useConnectionStore()
const account = useAccountStore()
const ui = useUiStore()
const stats = ref<SessionStats>()
const error = ref("")
const view = ref<View>("daily")
const chart = ref<HTMLElement>()
const views: View[] = ["daily", "weekly", "cumulative"]
/** Chinese calendars start the week on Monday. */
const weekStart = computed(() => locale.value.startsWith("zh") ? 1 : 0)
const shortName = computed(() => account.name?.split("@")[0] || account.name)
const tiles = computed(() => {
  if (stats.value === undefined) return []
  const summary = summarize(stats.value.days, stats.value.today)
  return [
    { key: "total", label: t("stats.total"), value: compactNumber(summary.total, locale.value) },
    { key: "peak", label: t("stats.peak"), value: compactNumber(summary.peak, locale.value) },
    { key: "longestTurn", label: t("stats.longestTurn"), value: duration(stats.value.longestTurnMs) },
    { key: "longestStreak", label: t("stats.longestStreak"), value: t("stats.days", { count: summary.longestStreak }, summary.longestStreak) },
    { key: "currentStreak", label: t("stats.currentStreak"), value: t("stats.days", { count: summary.currentStreak }, summary.currentStreak) },
  ]
})
const weeks = computed(() => stats.value === undefined ? [] : weekly(stats.value.days, stats.value.today, weekStart.value))
const running = computed(() => stats.value === undefined ? [] : cumulative(stats.value.days, stats.value.today, weekStart.value))
const dateFormat = computed(() => new Intl.DateTimeFormat(locale.value, { year: "numeric", month: "short", day: "numeric", timeZone: "UTC" }))
let generation = 0

function duration(ms: number | undefined): string {
  if (ms === undefined) return "—"
  const minutes = Math.floor(ms / 60_000)
  const hours = Math.floor(minutes / 60)
  if (hours > 0) return minutes % 60 > 0 ? t("stats.hoursMinutes", { hours, minutes: minutes % 60 }) : t("stats.hours", { hours })
  if (minutes > 0) return t("stats.minutes", { minutes })
  return t("stats.seconds", { seconds: Math.floor(ms / 1000) })
}

async function load(): Promise<void> {
  if (connection.phase !== "connected") return
  const request = ++generation
  try {
    const value = await connection.client.call("session.stats", {}, readSessionStats)
    if (request !== generation) return
    stats.value = value
    error.value = ""
  } catch (cause) {
    if (request === generation) error.value = cause instanceof Error && cause.message ? cause.message : String(cause)
  }
}

/** A window too narrow for a whole chart scrolls it, starting from the newest end. */
watch([view, stats], async () => {
  await nextTick()
  const element = chart.value
  if (element !== undefined) element.scrollLeft = element.scrollWidth
}, { flush: "post" })
watch(() => connection.phase, (phase) => {
  if (phase !== "connected") return
  void load()
  if (!account.loaded) void account.refresh()
}, { immediate: true })
</script>

<template>
  <section class="stats-page">
    <header class="session-header" data-tauri-drag-region="deep">
      <button v-if="ui.shellMode === 'compact'" class="ui-icon-button session-nav" data-variant="ghost" data-size="md" type="button" :aria-label="t('sidebar.openMenu')" @click="ui.drawerOpen = true"><Menu aria-hidden="true" /></button>
      <h1>{{ t("stats.title") }}</h1>
    </header>
    <div class="stats-body app-scroll-viewport">
      <p v-if="error" class="ui-banner" data-tone="danger" role="alert">{{ error }}</p>
      <div v-if="account.name !== undefined" class="stats-profile">
        <span class="stats-avatar" aria-hidden="true">{{ shortName?.charAt(0).toUpperCase() }}</span>
        <div class="stats-identity">
          <p class="stats-name">{{ shortName }}</p>
          <p v-if="account.email" class="stats-email">{{ account.email }}</p>
        </div>
      </div>
      <template v-if="stats">
        <dl class="stats-tiles">
          <div v-for="tile in tiles" :key="tile.key" class="stats-tile">
            <dt>{{ tile.label }}</dt>
            <dd>{{ tile.value }}</dd>
          </div>
        </dl>
        <section class="stats-activity" aria-labelledby="stats-activity-title">
          <header class="stats-activity-header">
            <h2 id="stats-activity-title">{{ t("stats.activity") }}</h2>
            <div class="ui-segmented" role="group" aria-labelledby="stats-activity-title">
              <button v-for="option in views" :key="option" type="button" :aria-pressed="view === option" @click="view = option">{{ t(`stats.${option}`) }}</button>
            </div>
          </header>
          <div ref="chart" class="stats-chart app-scroll-viewport">
            <UsageCalendar v-if="view === 'daily'" :days="stats.days" :today="stats.today" :week-start="weekStart" />
            <UsageBars v-else-if="view === 'weekly'" :weeks="weeks" />
            <UsageCumulative v-else :points="running" />
          </div>
          <table class="sr-only">
            <caption>{{ t("stats.activity") }}</caption>
            <tbody>
              <tr v-for="day in stats.days" :key="day.date">
                <th scope="row">{{ dateFormat.format(new Date(`${day.date}T00:00:00Z`)) }}</th>
                <td>{{ day.tokens }} tokens</td>
              </tr>
            </tbody>
          </table>
        </section>
      </template>
    </div>
  </section>
</template>

<style scoped>
.stats-page { display: grid; min-width: 0; min-height: 0; grid-template-rows: auto minmax(0, 1fr); overflow: hidden; }
.stats-page > .session-header > h1 { grid-area: 1 / 2 / 3 / 4; }
.stats-body { display: grid; min-height: 0; grid-template-columns: minmax(0, 1fr); align-content: start; gap: var(--space-6); overflow-y: auto; padding: var(--space-6) clamp(var(--space-4), 4vw, var(--space-8)); }
.stats-body > * { width: 100%; max-width: 880px; margin: 0 auto; }
.stats-profile { display: flex; align-items: center; gap: var(--space-4); }
.stats-avatar { display: grid; width: 56px; height: 56px; flex: none; place-items: center; border-radius: 50%; background: var(--muted-foreground); color: var(--background); font-size: var(--text-subtitle); font-weight: var(--weight-semibold); line-height: 1; }
.stats-identity { min-width: 0; }
.stats-identity > p { margin: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.stats-name { font-size: var(--text-subtitle); font-weight: var(--weight-semibold); line-height: var(--leading-tight); }
.stats-identity > .stats-email { margin-top: var(--space-1); color: var(--muted-foreground); font-size: var(--text-sm); }
.stats-tiles { display: grid; grid-template-columns: repeat(auto-fit, minmax(128px, 1fr)); gap: var(--space-4); }
.stats-tile { display: flex; min-width: 0; flex-direction: column-reverse; gap: var(--space-1); }
.stats-tile dt { color: var(--muted-foreground); font-size: var(--text-sm); }
.stats-tile dd { margin: 0; font-size: var(--text-title); font-weight: var(--weight-semibold); line-height: var(--leading-tight); white-space: nowrap; }
.stats-activity { padding: var(--space-4) var(--space-5) var(--space-5); border: 1px solid var(--border); border-radius: var(--radius-lg); background: var(--card); }
.stats-activity-header { display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: var(--space-3); margin-bottom: var(--space-4); }
.stats-activity-header h2 { margin: 0; font-size: var(--text-md); font-weight: var(--weight-medium); }
.stats-chart { overflow: auto hidden; }
</style>
