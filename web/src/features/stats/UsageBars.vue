<script setup lang="ts">
import { computed } from "vue"
import { useI18n } from "vue-i18n"
import { calendarDate, compactNumber, ticks, type Point } from "./stats"
import UsageAxes from "./UsageAxes.vue"

/** Tokens used each week, one column a week. */
const props = defineProps<{ weeks: Point[] }>()
const { locale } = useI18n()
const scale = computed(() => ticks(Math.max(0, ...props.weeks.map((week) => week.tokens))))
const top = computed(() => scale.value[scale.value.length - 1] || 1)
/** About six dates along the axis, the newest week always among them. */
const labelEvery = computed(() => Math.max(1, Math.ceil(props.weeks.length / 6)))
const dayFormat = computed(() => new Intl.DateTimeFormat(locale.value, { month: "numeric", day: "numeric", timeZone: "UTC" }))
const rangeFormat = computed(() => new Intl.DateTimeFormat(locale.value, { year: "numeric", month: "short", day: "numeric", timeZone: "UTC" }))

function describe(week: Point): string {
  return `${compactNumber(week.tokens, locale.value)} tokens · ${rangeFormat.value.formatRange(calendarDate(week.day), calendarDate(week.day + 6))}`
}

function labelled(index: number): boolean {
  return (props.weeks.length - 1 - index) % labelEvery.value === 0
}
</script>

<template>
  <UsageAxes :ticks="scale">
    <div class="bars">
      <div v-for="week in weeks" :key="week.day" class="bar-column" v-tooltip="describe(week)">
        <span v-if="week.tokens > 0" class="bar" :style="{ height: `${week.tokens / top * 100}%` }" />
      </div>
    </div>
    <template #dates>
      <span v-for="(week, index) in weeks" :key="week.day" class="bar-date">{{ labelled(index) ? dayFormat.format(calendarDate(week.day)) : "" }}</span>
    </template>
  </UsageAxes>
</template>

<style scoped>
.bars { position: absolute; inset: 0; display: flex; }
.bar-column { display: flex; min-width: 0; flex: 1; align-items: flex-end; justify-content: center; }
.bar { width: min(24px, calc(100% - 2px)); border-radius: 4px 4px 0 0; background: var(--primary); transition: opacity var(--duration-hover) ease; }
.bar-column:hover > .bar { opacity: .75; }
.bar-date { display: flex; min-width: 0; flex: 1; justify-content: center; white-space: nowrap; }
</style>
