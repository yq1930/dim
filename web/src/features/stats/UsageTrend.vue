<script setup lang="ts">
import { computed, ref } from "vue"
import { useI18n } from "vue-i18n"
import { calendarDate, compactNumber, ticks, type Column, type Unit } from "./stats"
import UsageAxes from "./UsageAxes.vue"

/**
 * Tokens a column, stacked by series from the bottom in `series` order; slot 0 is "Other".
 * The legend reads out the range, or the column under the pointer.
 */
const props = defineProps<{ columns: Column[]; unit: Unit; series: { slot: number; name: string }[] }>()
const { t, locale } = useI18n()
const hovered = ref<number>()
const scale = computed(() => ticks(Math.max(0, ...props.columns.map((column) => column.tokens))))
const top = computed(() => scale.value[scale.value.length - 1] || 1)
const hourFormat = computed(() => new Intl.DateTimeFormat(locale.value, { hour: "2-digit", minute: "2-digit", hourCycle: "h23", timeZone: "UTC" }))
const dayFormat = computed(() => new Intl.DateTimeFormat(locale.value, { month: "numeric", day: "numeric", timeZone: "UTC" }))
const dateFormat = computed(() => new Intl.DateTimeFormat(locale.value, { year: "numeric", month: "short", day: "numeric", timeZone: "UTC" }))
const readout = computed(() => {
  const column = hovered.value === undefined ? undefined : props.columns[hovered.value]
  const shown = column === undefined ? props.columns : [column]
  return {
    label: column === undefined ? t("stats.rangeTotal") : describe(column),
    tokens: shown.reduce((sum, item) => sum + item.tokens, 0),
    series: props.series.map((item) => ({ ...item, tokens: shown.reduce((sum, entry) => sum + (entry.slots.get(item.slot) ?? 0), 0) })),
  }
})
/** About eight dates along the axis, the newest column among them; every third hour. */
const labelEvery = computed(() => props.unit === "hour" ? 3 : Math.max(1, Math.ceil(props.columns.length / 8)))

function hour(start: number): string {
  return hourFormat.value.format(new Date(Date.UTC(1970, 0, 1, start)))
}

function describe(column: Column): string {
  if (props.unit === "hour") return hour(column.start)
  if (props.unit === "week") return dateFormat.value.formatRange(calendarDate(column.start), calendarDate(column.start + 6))
  return dateFormat.value.format(calendarDate(column.start))
}

function axisLabel(column: Column, index: number): string {
  const shown = props.unit === "hour" ? index % labelEvery.value === 0 : (props.columns.length - 1 - index) % labelEvery.value === 0
  if (!shown) return ""
  return props.unit === "hour" ? hour(column.start) : dayFormat.value.format(calendarDate(column.start))
}
</script>

<template>
  <div class="usage-trend">
    <div class="trend-readout">
      <p class="trend-total"><span>{{ readout.label }}</span><strong>{{ compactNumber(readout.tokens, locale) }}</strong></p>
      <ul v-if="series.length > 1" class="trend-legend">
        <li v-for="item in readout.series" :key="item.slot">
          <span class="trend-swatch" :style="{ background: `var(--series-${item.slot})` }" aria-hidden="true" />
          <span class="trend-name">{{ item.name }}</span>
          <span class="trend-value">{{ compactNumber(item.tokens, locale) }}</span>
        </li>
      </ul>
    </div>
    <UsageAxes :ticks="scale">
      <div class="trend-columns" @mouseleave="hovered = undefined">
        <div v-for="(column, index) in columns" :key="column.start" class="trend-column" :data-active="hovered === index || undefined" @mouseenter="hovered = index">
          <div v-if="column.tokens > 0" class="trend-stack" :style="{ height: `${column.tokens / top * 100}%` }">
            <template v-for="item in series" :key="item.slot">
              <span v-if="column.slots.get(item.slot)" class="trend-segment" :style="{ flexGrow: column.slots.get(item.slot), background: `var(--series-${item.slot})` }" />
            </template>
          </div>
        </div>
      </div>
      <template #dates>
        <span v-for="(column, index) in columns" :key="column.start" class="trend-date">{{ axisLabel(column, index) }}</span>
      </template>
    </UsageAxes>
    <table class="sr-only">
      <tbody>
        <tr v-for="column in columns" :key="column.start">
          <th scope="row">{{ describe(column) }}</th>
          <td>{{ column.tokens }} tokens</td>
        </tr>
      </tbody>
    </table>
  </div>
</template>

<style scoped>
.usage-trend { display: grid; gap: var(--space-3); }
.trend-readout { display: grid; gap: var(--space-2); min-height: calc(2 * 1.45em + var(--space-2)); font-size: var(--text-sm); line-height: var(--leading-snug); }
.trend-total { display: flex; align-items: baseline; gap: var(--space-2); margin: 0; color: var(--muted-foreground); }
.trend-total > strong { color: var(--foreground); font-size: var(--text-md); font-weight: var(--weight-semibold); font-variant-numeric: tabular-nums; }
.trend-legend { display: flex; flex-wrap: wrap; gap: var(--space-1) var(--space-4); margin: 0; padding: 0; list-style: none; }
.trend-legend > li { display: flex; min-width: 0; align-items: center; gap: 6px; }
.trend-swatch { width: 10px; height: 10px; flex: none; border-radius: 2px; }
.trend-name { color: var(--muted-foreground); white-space: nowrap; }
.trend-value { font-variant-numeric: tabular-nums; }
.trend-columns { position: absolute; inset: 0; display: flex; }
.trend-column { display: flex; min-width: 0; flex: 1; align-items: flex-end; justify-content: center; }
.trend-stack { display: flex; width: min(24px, calc(100% - 2px)); flex-direction: column-reverse; overflow: hidden; border-radius: 4px 4px 0 0; transition: opacity var(--duration-hover) ease; }
.trend-segment { min-height: 0; flex-basis: 0; box-sizing: border-box; }
.trend-segment + .trend-segment { border-bottom: 2px solid var(--card); }
.trend-columns:hover > .trend-column:not([data-active]) > .trend-stack { opacity: .5; }
.trend-date { display: flex; min-width: 0; flex: 1; justify-content: center; white-space: nowrap; }
</style>
