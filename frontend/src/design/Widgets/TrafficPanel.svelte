<script lang="ts">
  import type { Snippet } from "svelte";
  import Button from "../DesignButton.svelte";
  import ButtonGroup from "../DesignButtonGroup.svelte";
  import { trafficForPeriod, type TrafficPeriod } from "../../services/traffic-period";
  import DesignCard from "../DesignCard.svelte";
  import TrafficChart from "./TrafficChart.svelte";
  import TrafficTable, { type DailyTraffic } from "./TrafficTable.svelte";
  let {days, lang, t, actions, periods = false, borderless = false}: {
    days: DailyTraffic[];
    lang: string;
    t: (key: string) => string;
    actions?: Snippet;
    periods?: boolean;
    borderless?: boolean;
  } = $props();
  const choices = ["week", "month", "day", "year"] as const;
  let period = $state<TrafficPeriod>("week");
  const rows = $derived(periods ? trafficForPeriod(days, period) : days);
  const monthly = $derived(periods && period === "year");
</script>

{#snippet controls()}
  {@render actions?.()}
  <ButtonGroup label={t("trafficPeriod")}>
    {#each choices as choice}
      <Button size="small" variant={period === choice ? "primary" : "secondary"}
        pressed={period === choice} onclick={() => period = choice}>{t("trafficPeriod_" + choice)}</Button>
    {/each}
  </ButtonGroup>
{/snippet}

<DesignCard {borderless} icon="queue" title={t(periods ? "trafficTitle" : "overviewTraffic")} wide subtitle={periods ? undefined : t("eyebrowTraffic")} actions={periods ? controls : actions}>
  <TrafficChart days={rows} {monthly} totalLabel={periods ? t("trafficPeriodTotal") : t("trafficWeekTotal")} {lang} {t}/>
  <TrafficTable days={rows} {monthly} {lang} {t}/>
</DesignCard>
