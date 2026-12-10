import type { AccountUsage } from "../../rpc/management"

type Text = (english: string, chinese: string) => string

export function planStatus(status: string, text: Text): string {
  switch (status) {
    case "active": return text("Active", "生效中")
    case "trialing": return text("Trial", "试用中")
    case "expired": return text("Expired", "已到期")
    case "canceled": case "cancelled": return text("Cancelled", "已取消")
    case "past_due": return text("Payment due", "待续费")
    default: return status
  }
}

export function planPrice(plan: NonNullable<AccountUsage["plan"]>, locale: string, text: Text): string {
  const amount = (plan.priceAmount ?? 0) / 100
  let value: string
  try { value = plan.priceCurrency ? amount.toLocaleString(locale, { style: "currency", currency: plan.priceCurrency }) : amount.toLocaleString(locale, { minimumFractionDigits: 2 }) }
  catch { value = `${amount.toLocaleString(locale, { minimumFractionDigits: 2 })} ${plan.priceCurrency}` }
  const per = { day: text("day", "日"), week: text("week", "周"), month: text("month", "月"), year: text("year", "年") }[plan.priceInterval ?? ""] ?? plan.priceInterval
  return per ? `${value} / ${per}` : value
}

export type Meter = { id: string; label: string; used?: number; total?: number; remaining?: number; unit?: string; unlimited?: boolean; expires?: string }

/** Credits, then the token windows, then the plan's features. */
export function usageMeters(usage: AccountUsage, labels: { credits: string; hours: (n: number) => string; days: (n: number) => string }): Meter[] {
  const rows: Meter[] = []
  if (usage.credits) rows.push({ id: "credits", label: labels.credits, used: usage.credits.usedUnits, total: usage.credits.totalUnits, remaining: usage.credits.remainingUnits, unlimited: usage.credits.unlimited, expires: usage.credits.resetsAt })
  for (const w of usage.windows) rows.push({ id: `window-${w.durationHours}`, label: w.durationHours % 24 === 0 ? labels.days(w.durationHours / 24) : labels.hours(w.durationHours), used: w.tokenUsed, total: w.tokenCap, unit: "tokens", expires: w.expiresAt })
  for (const f of usage.features) rows.push({ id: f.key, label: f.key, used: f.used, total: f.allowance, remaining: f.remaining, unit: f.unit, unlimited: f.unlimited, expires: f.periodEnd })
  return rows
}
