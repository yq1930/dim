<script setup lang="ts">
import { computed } from "vue"
import { useI18n } from "vue-i18n"
import { calendarDate, compactNumber, ticks, type Point } from "./stats"
import UsageAxes from "./UsageAxes.vue"

/** The running token total at the end of each day. */
const props = defineProps<{ points: Point[] }>()
const { locale } = useI18n()
const scale = computed(() => ticks(props.points[props.points.length - 1]?.tokens ?? 0))
const top = computed(() => scale.value[scale.value.length - 1] || 1)
/** Each day takes an equal slot of the width, its point at the slot's middle, under its hover column. */
const slots = computed(() => Math.max(1, props.points.length))
const line = computed(() => props.points.map((point, index) => `${index === 0 ? "M" : "L"}${index + 0.5} ${100 - point.tokens / top.value * 100}`).join(" "))
const area = computed(() => `${line.value} L${slots.value - 0.5} 100 L0.5 100 Z`)
/** Five dates along the axis: the first, the last, and three between. */
const dates = computed(() => {
  const last = props.points.length - 1
  return [...new Set([0, 0.25, 0.5, 0.75, 1].map((share) => Math.round(share * last)))]
    .flatMap((index) => {
      const point = props.points[index]
      return point === undefined ? [] : [{ index, day: point.day }]
    })
})
const dayFormat = computed(() => new Intl.DateTimeFormat(locale.value, { month: "numeric", day: "numeric", timeZone: "UTC" }))
const dateFormat = computed(() => new Intl.DateTimeFormat(locale.value, { year: "numeric", month: "short", day: "numeric", timeZone: "UTC" }))

function describe(point: Point): string {
  return `${compactNumber(point.tokens, locale.value)} tokens · ${dateFormat.value.format(calendarDate(point.day))}`
}
</script>

<template>
  <UsageAxes :ticks="scale">
    <svg class="lines" :viewBox="`0 0 ${slots} 100`" preserveAspectRatio="none">
      <path class="area" :d="area" />
      <path class="line" :d="line" />
    </svg>
    <div class="hits">
      <div v-for="point in points" :key="point.day" class="hit" v-tooltip="describe(point)">
        <span class="dot" :style="{ bottom: `${point.tokens / top * 100}%` }" />
      </div>
    </div>
    <template #dates>
      <span v-for="date in dates" :key="date.day" class="date" :style="{ left: `${(date.index + 0.5) / slots * 100}%` }">{{ dayFormat.format(calendarDate(date.day)) }}</span>
    </template>
  </UsageAxes>
</template>

<style scoped>
.lines { position: absolute; inset: 0; width: 100%; height: 100%; overflow: visible; }
.area { fill: var(--primary); fill-opacity: .1; }
.line { fill: none; stroke: var(--primary); stroke-width: 2; stroke-linecap: round; stroke-linejoin: round; vector-effect: non-scaling-stroke; }
.hits { position: absolute; inset: 0; display: flex; }
.hit { position: relative; min-width: 0; flex: 1; }
.hit:hover::before { position: absolute; top: 0; bottom: 0; left: 50%; width: 1px; background: var(--border-strong); content: ""; }
.dot { position: absolute; left: 50%; display: none; width: 10px; height: 10px; border: 2px solid var(--card); border-radius: 50%; background: var(--primary); transform: translate(-50%, 50%); }
.hit:hover > .dot { display: block; }
.date { position: absolute; top: 6px; transform: translateX(-50%); white-space: nowrap; }
.date:first-child { transform: none; }
.date:last-child { transform: translateX(-100%); }
</style>
