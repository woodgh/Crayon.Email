import type { DailyTraffic } from "../design/Widgets/TrafficTable.svelte";

export type TrafficPeriod = "week" | "month" | "day" | "year";
const dayMs = 86400000;

export function trafficForPeriod(days: DailyTraffic[], period: TrafficPeriod, now = new Date()): DailyTraffic[] {
  const today = Math.floor(now.getTime() / dayMs);
  const year = now.getUTCFullYear();
  const start = period === "week" ? today - 6 : period === "day" ? today
    : Date.UTC(year, period === "month" ? now.getUTCMonth() : 0, 1) / dayMs;
  const rows = days.filter(row => row.utc_day >= start && row.utc_day <= today);
  if (period !== "year") return rows;

  const months = new Map<number, DailyTraffic>();
  for (const row of rows) {
    const month = new Date(row.utc_day * dayMs).getUTCMonth();
    const total = months.get(month);
    if (!total) {
      months.set(month, { ...row, utc_day: Date.UTC(year, month, 1) / dayMs });
      continue;
    }
    total.received += row.received;
    total.submitted += row.submitted;
    total.spam_deliveries = total.spam_deliveries === null || row.spam_deliveries === null
      ? null : total.spam_deliveries + row.spam_deliveries;
    total.forwarded_deliveries = total.forwarded_deliveries === undefined || row.forwarded_deliveries === undefined
      ? undefined : total.forwarded_deliveries + row.forwarded_deliveries;
  }
  return [...months.values()];
}
