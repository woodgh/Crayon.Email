export function groupMailByDay<T>(items: readonly T[], timestamp: (item: T) => number) {
  const groups: { day: string; date: number; items: T[] }[] = [];
  for (const item of items) {
    const date = timestamp(item);
    const day = new Date(date * 1000).toDateString();
    const last = groups.at(-1);
    if (last?.day === day) last.items.push(item);
    else groups.push({ day, date, items: [item] });
  }
  return groups;
}
