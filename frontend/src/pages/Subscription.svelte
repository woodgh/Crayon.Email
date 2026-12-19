<script lang="ts">
  import {onMount} from "svelte";
  import {api} from "../services/api";
  import Card from "../design/DesignCard.svelte";
  import Button from "../design/DesignButton.svelte";
  import Badge from "../design/DesignBadge.svelte";
  import Table from "../design/DesignTable.svelte";

  type Plan = {
    status: string; amount: number; currency: string; interval: string;
    current_period_end: string | null; cancel_at_period_end: boolean; started_at: string | null;
  };
  type Order = {created_at: string; status: string; amount: number; currency: string; reason: string; name: string};
  type Info = {paid: boolean; subscription: Plan | null; orders: Order[] | null};

  let {t, lang}: {t: (key: string) => string; lang: string} = $props();
  let info = $state<Info | null>(null), busy = $state(true), failed = $state(false);

  async function load() {
    busy = true;
    failed = false;
    try { info = await api<Info>("account/subscription"); }
    catch { failed = true; }
    finally { busy = false; }
  }
  async function openBilling() {
    busy = true;
    try {
      const {url} = await api<{url: string}>("account/subscription/session", "POST", {});
      window.location.assign(url);
    } catch { busy = false; failed = true; }
  }
  onMount(() => { void load(); });

  /** Polar sends amounts in the currency's minor unit (cents). */
  function money(amount: number, currency: string) {
    return new Intl.NumberFormat(lang, {style: "currency", currency: currency.toUpperCase()}).format(amount / 100);
  }
  function day(value: string | null) {
    return value ? new Date(value).toLocaleDateString(lang, {year: "numeric", month: "long", day: "numeric"}) : "—";
  }
  /** Shows a translated label only for values Polar documents; anything else appears as sent. */
  function known(prefix: string, value: string, values: string[]) {
    return values.includes(value) ? t(prefix + value) : value;
  }
  const intervals = ["day", "week", "month", "year"];
  const reasons = ["purchase", "subscription_create", "subscription_cycle", "subscription_update", "subscription_meter_cycle"];
  const statuses = ["paid", "pending", "refunded", "partially_refunded", "draft", "void"];
  function orderTone(status: string) {
    return status === "paid" ? "success" : status === "pending" || status === "partially_refunded" ? "warning" : "neutral";
  }
</script>

<Card borderless icon="limits" title={t("userSubscription")}>
  {#if busy && !info}
    <p role="status">{t("loading")}</p>
  {:else if failed || !info}
    <p role="status">{t("billingUnavailable")}</p>
    <div><Button onclick={load}>{t("retry")}</Button></div>
  {:else}
    {@const plan = info.subscription}
    <section class="plan" aria-label={t("subscriptionPlan")}>
      <div class="plan-head">
        <h3>{t(plan ? "landingPlanProName" : "landingPlanFreeName")}</h3>
        {#if plan}
          {#if plan.cancel_at_period_end}<Badge tone="warning">{t("subscriptionCanceling")}</Badge>
          {:else}<Badge tone="success">{t(plan.status === "trialing" ? "subscriptionTrialing" : "subscriptionActive")}</Badge>{/if}
        {/if}
      </div>
      {#if plan}
        <dl>
          {#if typeof plan.amount === "number" && plan.currency}<div><dt>{t("subscriptionPrice")}</dt><dd>{money(plan.amount, plan.currency)} / {known("subscriptionInterval_", plan.interval, intervals)}</dd></div>{/if}
          <div><dt>{t(plan.cancel_at_period_end ? "subscriptionEnds" : "subscriptionRenews")}</dt><dd>{day(plan.current_period_end)}</dd></div>
          <div><dt>{t("subscriptionStarted")}</dt><dd>{day(plan.started_at)}</dd></div>
        </dl>
      {:else}
        <p class="note">{t("subscriptionFreeText")}</p>
      {/if}
      <div><Button disabled={busy} onclick={openBilling}>{t(plan ? "billingManage" : "landingPlanProAction")}</Button></div>
    </section>

    <section class="history" aria-labelledby="subscription-history">
      <h3 id="subscription-history">{t("subscriptionHistory")}</h3>
      {#if info.orders === null}
        <p class="note" role="status">{t("subscriptionHistoryUnavailable")}</p>
      {:else if !info.orders.length}
        <p class="note">{t("subscriptionHistoryEmpty")}</p>
      {:else}
        <Table fitRows>
          <table aria-labelledby="subscription-history">
            <thead><tr>
              <th scope="col">{t("subscriptionDate")}</th>
              <th scope="col">{t("subscriptionItem")}</th>
              <th scope="col" class="amount">{t("subscriptionAmount")}</th>
              <th scope="col">{t("subscriptionStatus")}</th>
            </tr></thead>
            <tbody>
              {#each info.orders as order (order.created_at + order.amount)}
                <tr>
                  <td>{day(order.created_at)}</td>
                  <td><span class="item">{order.name || "—"}</span> <span class="reason">{known("orderReason_", order.reason, reasons)}</span></td>
                  <td class="amount">{money(order.amount, order.currency)}</td>
                  <td><Badge tone={orderTone(order.status)}>{known("orderStatus_", order.status, statuses)}</Badge></td>
                </tr>
              {/each}
            </tbody>
          </table>
        </Table>
      {/if}
    </section>
  {/if}
</Card>

<style>
  section { display: grid; gap: var(--space-md); }
  section + section { margin-top: var(--space-xl); }
  h3 {
    margin: 0;
    font-size: var(--text-body-bold-size);
    line-height: var(--text-body-bold-line);
    font-weight: var(--text-body-bold-weight);
  }
  .plan-head { display: flex; align-items: center; gap: var(--space-sm); flex-wrap: wrap; }
  dl, dd { margin: 0; }
  dl > div {
    display: flex;
    justify-content: space-between;
    gap: var(--space-md);
    padding-block: var(--space-sm);
    border-bottom: var(--size-border) solid var(--color-divider);
  }
  dt { color: var(--color-text-secondary); }
  dd { font-variant-numeric: tabular-nums; text-align: end; }
  .note { margin: 0; color: var(--color-text-secondary); }
  th, td { padding: var(--space-sm) var(--space-md); }
  table .amount { text-align: end; }
  .reason {
    color: var(--color-text-secondary);
    font-size: var(--text-caption-size);
    line-height: var(--text-caption-line);
  }
</style>
