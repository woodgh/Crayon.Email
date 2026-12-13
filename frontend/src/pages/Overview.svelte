<script lang="ts">
  import PageTitle from "../design/Widgets/PageTitle.svelte";
  import type { DailyTraffic } from "../design/Widgets/TrafficTable.svelte";
  import TrafficPanel from "../design/Widgets/TrafficPanel.svelte";
  import QueueSummary, { type QueueTotals } from "../design/Widgets/QueueSummary.svelte";
  import MetricList from "../design/Widgets/MetricList.svelte";
  import { formatBytes } from "../services/format";
  import { onMount } from "svelte";
  import { api, ApiError } from "../services/api";
  import Card from "../design/DesignCard.svelte";

  let {
    t,
    lang,
    expired,
  }: {
    t: (s: string) => string;
    lang: string;
    expired: () => void;
  } = $props();
  type Snapshot = {
    smtp_connections: number;
    imap_connections: number;
    domains: number;
    accounts: number;
    mailbox_bytes: number;
    daily_traffic: DailyTraffic[];
    queue?: QueueTotals;
  };
  let snapshot = $state<Snapshot | null>(null),
    error = $state(""),
    loading = $state(false);
  let active = false;
  async function refresh() {
    if (!active || loading) return;
    loading = true;
    try {
      const data = await api<Snapshot>("statistics/dashboard");
      if (active) {
        snapshot = data;
        error = "";
      }
    } catch (e) {
      if (!active) return;
      if (e instanceof ApiError && (e.status === 401 || e.status === 403)) {
        snapshot = null;
        expired();
        return;
      }
      error = "overviewUnavailable";
    } finally {
      if (active) loading = false;
    }
  }
  onMount(() => {
    active = true;
    const whenVisible = () => {
      if (!document.hidden) void refresh();
    };
    whenVisible();
    const timer = window.setInterval(whenVisible, 15000);
    document.addEventListener("visibilitychange", whenVisible);
    return () => {
      active = false;
      window.clearInterval(timer);
      document.removeEventListener("visibilitychange", whenVisible);
    };
  });
  const count = (value: number) => value.toLocaleString(lang);
  const serverMetrics = $derived(snapshot ? [
    [t("domains"), count(snapshot.domains)],
    [t("accounts"), count(snapshot.accounts)],
    [t("overviewMailbox"), formatBytes(snapshot.mailbox_bytes, lang)],
  ] : []);
  const connections = $derived(snapshot ? [
    ["SMTP", count(snapshot.smtp_connections)],
    ["IMAP", count(snapshot.imap_connections)],
  ] : []);
</script>

<div class="stack overview">
  <PageTitle title={t("dashboardMenu")}/>
  {#if error}<p class="alert" role="alert"><span aria-hidden="true">!</span>{t(error)}</p>{/if}
  {#if snapshot}
    <div class="metrics">
      <MetricList icon="dns" title={t("overviewMailServer")} rows={serverMetrics}/>
      <MetricList icon="connections" title={t("overviewConnections")} rows={connections}/>
    </div>
    <TrafficPanel days={snapshot.daily_traffic} {lang} {t}/>
    {#if snapshot.queue}<Card icon="queue" title={t("mailQueue")} subtitle={t("eyebrowQueue")}>
      <QueueSummary totals={snapshot.queue} {lang} {t}/>
    </Card>{/if}
  {:else if loading}
    <!-- The shared loading indicator is shown while the request is pending. -->
  {/if}
</div>

<style>
  .overview {
    gap: var(--space-xl);
  }
  .alert {
    display: flex;
    align-items: center;
    gap: var(--space-sm);
    margin: 0;
    padding: var(--space-md) var(--space-lg);
    border: var(--size-border) solid var(--color-danger);
    border-radius: var(--radius-md);
    color: var(--color-danger);
  }
  .alert span {
    display: grid;
    place-items: center;
    width: var(--size-icon);
    height: var(--size-icon);
    border-radius: var(--radius-full);
    background: var(--color-danger);
    color: var(--color-on-danger);
    font-size: var(--text-caption-size);
    font-weight: var(--text-body-bold-weight);
  }
  .overview { container-type: inline-size; }
  .metrics {
    display: grid;
    grid-template-columns: minmax(0, 3fr) minmax(0, 2fr);
    gap: var(--space-lg);
  }
  @container (max-width: 600px) {
    .metrics { grid-template-columns: minmax(0, 1fr); }
  }
</style>
