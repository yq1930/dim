import type { UsageDay } from "../../rpc/protocol"

const DAY_MS = 86_400_000
/** The daily view covers a year in whole weeks, as a contribution calendar does. */
export const CALENDAR_WEEKS = 53
const MIN_WEEKS = 12

/** Local dates (`YYYY-MM-DD`) as day numbers, so they subtract without time zones. */
export function dayNumber(date: string): number {
  const [year = 0, month = 1, day = 1] = date.split("-").map(Number)
  return Date.UTC(year, month - 1, day) / DAY_MS
}

export function dateOf(day: number): string {
  return new Date(day * DAY_MS).toISOString().slice(0, 10)
}

/** A day number as a UTC `Date`, for `Intl` formats given `timeZone: "UTC"`. */
export function calendarDate(day: number): Date {
  return new Date(day * DAY_MS)
}

export type Summary = { total: number; peak: number; longestStreak: number; currentStreak: number }

/** A streak is a run of days with usage; today's has not ended while yesterday had usage. */
export function summarize(days: UsageDay[], today: string): Summary {
  let total = 0
  let peak = 0
  let longestStreak = 0
  let run = 0
  let last: number | undefined
  for (const { date, tokens } of days) {
    const day = dayNumber(date)
    total += tokens
    peak = Math.max(peak, tokens)
    run = last !== undefined && day === last + 1 ? run + 1 : 1
    longestStreak = Math.max(longestStreak, run)
    last = day
  }
  const end = dayNumber(today)
  const currentStreak = last !== undefined && end - last <= 1 ? run : 0
  return { total, peak, longestStreak, currentStreak }
}

/** The first day of `day`'s week, weeks starting on `weekStart` (0 Sunday, 1 Monday). */
function weekOf(day: number, weekStart: number): number {
  const weekday = calendarDate(day).getUTCDay()
  return day - (weekday - weekStart + 7) % 7
}

export type CalendarCell = { day: number; tokens: number; level: number }

/** A year of days in week columns ending with today's week; a day after today has no cell. Shades are quartiles of the days with usage. */
export function calendar(days: UsageDay[], today: string, weekStart: number): (CalendarCell | undefined)[][] {
  const end = dayNumber(today)
  const start = weekOf(end, weekStart) - (CALENDAR_WEEKS - 1) * 7
  const tokens = new Map(days.map((item) => [dayNumber(item.date), item.tokens]))
  const used = [...tokens].filter(([day]) => day >= start && day <= end).map(([, value]) => value).sort((a, b) => a - b)
  const quartiles = [0.25, 0.5, 0.75].map((share) => used[Math.floor(share * (used.length - 1))] ?? 0)
  return Array.from({ length: CALENDAR_WEEKS }, (_, week) => Array.from({ length: 7 }, (_, row) => {
    const day = start + week * 7 + row
    if (day > end) return undefined
    const value = tokens.get(day) ?? 0
    return { day, tokens: value, level: value === 0 ? 0 : 1 + quartiles.filter((edge) => value > edge).length }
  }))
}

/** Where the window of the weekly and cumulative views starts: the week of the first usage within a year, at least twelve weeks back. */
function windowStart(days: UsageDay[], end: number, weekStart: number): number {
  const last = weekOf(end, weekStart)
  const first = days[0] === undefined ? last : weekOf(dayNumber(days[0].date), weekStart)
  return Math.min(Math.max(first, last - (CALENDAR_WEEKS - 2) * 7), last - (MIN_WEEKS - 1) * 7)
}

export type Point = { day: number; tokens: number }

export function weekly(days: UsageDay[], today: string, weekStart: number): Point[] {
  const end = dayNumber(today)
  const start = windowStart(days, end, weekStart)
  const weeks: Point[] = []
  for (let day = start; day <= end; day += 7) weeks.push({ day, tokens: 0 })
  for (const item of days) {
    const index = Math.floor((dayNumber(item.date) - start) / 7)
    const week = weeks[index]
    if (week !== undefined) week.tokens += item.tokens
  }
  return weeks
}

/** The running total at the end of each day in the window, counting usage from before it. */
export function cumulative(days: UsageDay[], today: string, weekStart: number): Point[] {
  const end = dayNumber(today)
  const start = windowStart(days, end, weekStart)
  const tokens = new Map(days.map((item) => [dayNumber(item.date), item.tokens]))
  let total = days.filter((item) => dayNumber(item.date) < start).reduce((sum, item) => sum + item.tokens, 0)
  const points: Point[] = []
  for (let day = start; day <= end; day++) {
    total += tokens.get(day) ?? 0
    points.push({ day, tokens: total })
  }
  return points
}

/** Axis ticks from zero past `max`, on steps of 1, 2, 2.5 or 5 times a power of ten. */
export function ticks(max: number, count = 4): number[] {
  if (max <= 0) return [0]
  const raw = max / count
  const power = 10 ** Math.floor(Math.log10(raw))
  const step = [1, 2, 2.5, 5, 10].map((factor) => factor * power).find((candidate) => candidate >= raw) ?? raw
  return Array.from({ length: Math.ceil(max / step) + 1 }, (_, index) => index * step)
}

const compactFormats = new Map<string, Intl.NumberFormat>()

/** 1.7亿, 5624万; 171M, 56M. */
export function compactNumber(value: number, locale: string): string {
  let format = compactFormats.get(locale)
  if (format === undefined) {
    format = new Intl.NumberFormat(locale, { notation: "compact" })
    compactFormats.set(locale, format)
  }
  return format.format(value)
}
