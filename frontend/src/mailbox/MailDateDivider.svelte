<script lang="ts">
  let { date, previous, lang }: {date: number; previous?: number; lang: string} = $props();
  const day = $derived(new Date(date * 1000));
  function label(day: Date, lang: string) {
    const today = new Date();
    const yesterday = new Date(today);
    yesterday.setDate(yesterday.getDate() - 1);
    const relative = new Intl.RelativeTimeFormat(lang, { numeric: "auto" });
    if (day.toDateString() === today.toDateString()) return relative.format(0, "day");
    if (day.toDateString() === yesterday.toDateString()) return relative.format(-1, "day");
    return day.toLocaleDateString(lang, { month: "long", day: "numeric", year: day.getFullYear() === today.getFullYear() ? undefined : "numeric" });
  }
</script>

{#if previous === undefined || day.toDateString() !== new Date(previous * 1000).toDateString()}
  <li class="day"><strong>{label(day, lang)}</strong></li>
{/if}

<style>
  .day { padding: var(--space-xs) var(--space-md); background: var(--color-soft); color: var(--color-text-secondary); font-size: var(--text-caption-size); }
</style>
