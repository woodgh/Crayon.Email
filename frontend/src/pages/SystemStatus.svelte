<script lang="ts">
  import PageTitle from "../design/Widgets/PageTitle.svelte";
  import CertificateEnrollment from "./CertificateEnrollment.svelte";
  import { formatBytes, formatUnit } from "../services/format";
  import { onMount } from "svelte";
  import { api, ApiError } from "../services/api";
  import Card from "../design/DesignCard.svelte";
  import Badge from "../design/DesignBadge.svelte";
  import Meter from "../design/DesignMeter.svelte";

  let {
    t,
    lang,
    expired,
  }: {
    t: (s: string) => string;
    lang: string;
    expired: () => void;
  } = $props();
  type TlsStatus = "current" | "expiring" | "expired" | "not_yet_valid";
  type Snapshot = {
    enrollment_available: boolean;
    acme: {
      staging: boolean;
      hostnames: string[];
      http_challenge_address: string | null;
      renewal: { state: "renewing" | "issuing" } | { state: "retry" | "scheduled"; at: number };
    } | null;
    dashboard_tls: { expires_at: number; status: TlsStatus } | null;
    available_disk_bytes: number | null;
    runtime: {
      version: string;
      uptime_seconds: number;
      process_cpu_percent: number | null;
      resident_memory_bytes: number | null;
    };
  };
  const tlsTones = { current: "success", expiring: "warning", expired: "danger", not_yet_valid: "danger" } as const;
  let snapshot = $state<Snapshot | null>(null),
    updated = $state<Date | null>(null),
    error = $state(""),
    loading = $state(false);
  let active = false;

  async function refresh() {
    if (!active || loading) return;
    loading = true;
    try {
      const data = await api<Snapshot>("statistics/overview");
      if (active) {
        snapshot = data;
        updated = new Date();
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
  function uptime(seconds: number) {
    const parts = [];
    for (const [name, divisor] of [
      ["day", 86400],
      ["hour", 3600],
      ["minute", 60],
      ["second", 1],
    ] as const) {
      const value = Math.floor(seconds / divisor);
      seconds %= divisor;
      if (value || (!parts.length && divisor === 1))
        parts.push(formatUnit(value, name, lang));
      if (parts.length === 2) break;
    }
    return parts.join(" ");
  }
  const known = <T,>(value: T | null, show: (v: T) => string) => (value === null ? t("overviewUnknown") : show(value));
  const cpu = $derived(snapshot?.runtime.process_cpu_percent ?? null);
</script>

<div class="page">
  <PageTitle icon="monitor" title={t("overviewSystem")}/>
  {#if error}<p class="alert" role="alert"><span aria-hidden="true">!</span>{t(error)}</p>{/if}
  {#if snapshot}
    <Card icon="monitor" title={t("overviewSystem")} subtitle={t("eyebrowSystem")}>
      <dl class="facts">
        <div class="row"><dt>{t("overviewVersion")}</dt><dd>{snapshot.runtime.version}</dd></div>
        <div class="row"><dt>{t("overviewUptime")}</dt><dd>{uptime(snapshot.runtime.uptime_seconds)}</dd></div>
        <div class="row tls"><dt>{t("overviewDashboardTls")}</dt><dd>{#if snapshot.dashboard_tls}
          {@const expiry = new Date(snapshot.dashboard_tls.expires_at * 1000)}
          <Badge tone={tlsTones[snapshot.dashboard_tls.status]}>{t("tlsValidity_" + snapshot.dashboard_tls.status)}</Badge>
          <time datetime={expiry.toISOString()} title={expiry.toLocaleString(lang)}>{expiry.toLocaleString(lang, {dateStyle:"short", timeStyle:"short"})}</time>
        {:else}{t("overviewUnknown")}{/if}</dd></div>
        <div class="row"><dt>{t("acmeMode")}</dt><dd>
          {t(snapshot.acme ? (snapshot.acme.staging ? "acmeStaging" : "acmeProduction") : "acmeOff")}
        </dd></div>
        {#if snapshot.acme}
          <div class="row"><dt>{t("acmeNames")}</dt><dd>{snapshot.acme.hostnames.join(", ")}</dd></div>
          {#if snapshot.acme.http_challenge_address}
            <div class="row"><dt>{t("acmeHttp")}</dt><dd>{snapshot.acme.http_challenge_address}</dd></div>
          {:else}
            <div class="row"><dt>{t("acmeValidation")}</dt><dd>{t("acmeDnsHook")}</dd></div>
          {/if}
          <div class="row"><dt>{t("acmeRenewal")}</dt><dd>
            {t("acme_" + snapshot.acme.renewal.state)}
            {#if "at" in snapshot.acme.renewal}
              <time datetime={new Date(snapshot.acme.renewal.at * 1000).toISOString()}>{new Date(snapshot.acme.renewal.at * 1000).toLocaleString(lang)}</time>
            {/if}
          </dd></div>
        {/if}
        <div class="row cpu"><dt>{t("overviewCpu")}</dt><dd class="metered">
          {known(cpu, v => (v / 100).toLocaleString(lang, { style: "percent", maximumFractionDigits: 1 }))}
          {#if cpu !== null}<Meter value={cpu} max={100}/>{/if}
        </dd></div>
        <div class="row"><dt>{t("overviewResidentMemory")}</dt><dd>{known(snapshot.runtime.resident_memory_bytes, v => formatBytes(v, lang))}</dd></div>
        <div class="row"><dt>{t("overviewFreeDisk")}</dt><dd>{known(snapshot.available_disk_bytes, v => formatBytes(v, lang))}</dd></div>
      </dl>
      {#if snapshot.enrollment_available}<CertificateEnrollment {t} {refresh} {expired} previous={snapshot.acme}/>{/if}
    </Card>
  {/if}
  {#if updated}<div class="updated">
    <span class="live" class:stale={!!error} aria-hidden="true"></span>
    <time datetime={updated.toISOString()}>{updated.toLocaleString(lang)}</time>
    <span>{t("overviewUpdated")}</span>
  </div>{/if}
</div>

<style>
  .facts {
    display: grid;
    margin: 0;
  }
  .row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-md);
    padding-block: var(--space-sm);
    border-bottom: var(--size-border) solid var(--color-divider);
  }
  .row:last-child {
    border-bottom: 0;
  }
  dt {
    color: var(--color-text-secondary);
  }
  dd {
    margin: 0;
    display: flex;
    align-items: center;
    gap: var(--space-sm);
    font-variant-numeric: tabular-nums;
  }
  .metered {
    flex: 1;
    max-width: calc(var(--space-xxxl) * 5);
    justify-content: flex-end;
  }
  .updated {
    display: flex;
    justify-content: center;
    min-width: 0;
    align-items: center;
    gap: var(--space-xs) var(--space-sm);
    color: var(--color-text-secondary);
    font-family: var(--font-family-mono);
    font-size: var(--text-caption-size);
    line-height: var(--text-caption-line);
  }
  .live {
    flex: none;
    width: var(--space-sm);
    height: var(--space-sm);
    border-radius: var(--radius-full);
    background: var(--color-success);
  }
  .live.stale {
    background: var(--color-danger);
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
</style>
