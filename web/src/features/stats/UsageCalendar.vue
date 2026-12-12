<script setup lang="ts">
import { computed } from "vue"
import { useI18n } from "vue-i18n"
import type { UsageDay } from "../../rpc/protocol"
import { CALENDAR_WEEKS, calendar, calendarDate, compactNumber } from "./stats"

/** A year of daily token use as a contribution calendar: one column a week, darker for more. */
const props = defineProps<{ days: UsageDay[]; today: string; weekStart: number }>()
const { t, locale } = useI18n()
const weeks = computed(() => calendar(props.days, props.today, props.weekStart))
/** The first day of 1970 that falls on each weekday, Sunday first. */
const WEEKDAY_EPOCH = [3, 4, 5, 6, 0, 1, 2]
const weekdays = computed(() => {
  const format = new Intl.DateTimeFormat(locale.value, { weekday: "short", timeZone: "UTC" })
  return Array.from({ length: 7 }, (_, row) => {
    const weekday = (props.weekStart + row) % 7
    return weekday % 2 === 1 && weekday < 6 ? format.format(calendarDate(WEEKDAY_EPOCH[weekday] ?? 0)) : ""
  })
})
/** A month is named over the first week that starts in it, unless the next name would crowd it. */
const months = computed(() => {
  const format = new Intl.DateTimeFormat(locale.value, { month: "short", timeZone: "UTC" })
  const labels: { week: number; text: string }[] = []
  let previous = -1
  weeks.value.forEach((week, index) => {
    const first = week[0]
    if (first === undefined) return
    const month = calendarDate(first.day).getUTCMonth()
    if (month !== previous) labels.push({ week: index, text: format.format(calendarDate(first.day)) })
    previous = month
  })
  return labels.filter((label, index) => (labels[index + 1]?.week ?? CALENDAR_WEEKS) - label.week >= 3)
})
const dateFormat = computed(() => new Intl.DateTimeFormat(locale.value, { year: "numeric", month: "short", day: "numeric", timeZone: "UTC" }))

function describe(day: number, tokens: number): string {
  return `${compactNumber(tokens, locale.value)} tokens · ${dateFormat.value.format(calendarDate(day))}`
}
</script>

<template>
  <div class="usage-calendar" aria-hidden="true">
    <div class="calendar-months" :style="{ gridTemplateColumns: `repeat(${CALENDAR_WEEKS}, minmax(0, 1fr))` }">
      <span v-for="label in months" :key="label.week" :style="{ gridColumn: `${label.week + 1} / span 3` }">{{ label.text }}</span>
    </div>
    <div class="calendar-weekdays">
      <span v-for="(label, row) in weekdays" :key="row">{{ label }}</span>
    </div>
    <div class="calendar-cells" :style="{ gridTemplateColumns: `repeat(${CALENDAR_WEEKS}, minmax(0, 1fr))` }">
      <template v-for="(week, column) in weeks" :key="column">
        <template v-for="(cell, row) in week" :key="row">
          <span v-if="cell" class="calendar-cell" :data-level="cell.level" v-tooltip="describe(cell.day, cell.tokens)" />
          <span v-else class="calendar-cell" data-future />
        </template>
      </template>
    </div>
    <div class="calendar-legend">
      <span>{{ t("stats.less") }}</span>
      <span v-for="level in 5" :key="level" class="calendar-cell" :data-level="level - 1" />
      <span>{{ t("stats.more") }}</span>
    </div>
  </div>
</template>

<style scoped>
.usage-calendar {
  /* The icon's water by depth, shallow to deep: a lighter bright lake (clears 2:1 on the card), bright lake, deep lake, deep blue. */
  --heat-0: #e1ebf0; --heat-1: #60bff4; --heat-2: #0e93e9; --heat-3: #0668bf; --heat-4: #093768;
  display: grid; min-width: 600px; grid-template-columns: auto minmax(0, 1fr); gap: 4px var(--space-2); color: var(--muted-foreground); font-size: var(--text-xs);
}
/* In the dark the busiest days rise to the surface: deep water up to the shallow water's light. */
:global(.dark .usage-calendar) { --heat-0: #1f2b3b; --heat-1: #094f92; --heat-2: #0668bf; --heat-3: #0e93e9; --heat-4: #88dcf9; }
.calendar-months { display: grid; grid-column: 2; line-height: 1; }
.calendar-months > span { white-space: nowrap; }
.calendar-weekdays { display: grid; grid-template-rows: repeat(7, minmax(0, 1fr)); row-gap: 3px; line-height: 1; }
.calendar-weekdays > span { display: flex; align-items: center; }
.calendar-cells { display: grid; grid-template-rows: repeat(7, auto); grid-auto-flow: column; gap: 3px; }
.calendar-cell { aspect-ratio: 1; border-radius: 2px; background: var(--heat-0); }
.calendar-cell[data-level="1"] { background: var(--heat-1); }
.calendar-cell[data-level="2"] { background: var(--heat-2); }
.calendar-cell[data-level="3"] { background: var(--heat-3); }
.calendar-cell[data-level="4"] { background: var(--heat-4); }
.calendar-cells > .calendar-cell:not([data-future]):hover { outline: 1px solid var(--foreground); outline-offset: 1px; }
.calendar-cell[data-future] { visibility: hidden; }
.calendar-legend { display: flex; grid-column: 2; align-items: center; justify-content: flex-end; gap: 3px; margin-top: var(--space-1); }
.calendar-legend > .calendar-cell { width: 10px; }
.calendar-legend > span:first-child { margin-right: 2px; }
.calendar-legend > span:last-child { margin-left: 2px; }
</style>
