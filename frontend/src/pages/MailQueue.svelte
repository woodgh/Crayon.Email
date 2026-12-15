<script module lang="ts">
  import { api, ApiError } from "../services/api";
  const failureLabels: Record<string, string> = {
    "4.2.2": "queueMailboxFull",
    "4.3.1": "queueRemoteStorage",
    "4.3.2": "queueRemoteBusy",
    "5.1.1": "queueUnknownRecipient",
    "5.1.2": "queueUnknownDomain",
    "5.1.3": "queueInvalidRecipient",
    "5.1.10": "queueNullMx",
    "5.2.2": "queueMailboxFull",
    "5.2.3": "queueRecipientSize",
    "5.3.4": "queueSystemSize",
    "5.7.1": "queuePolicyRefused",
    "5.4.6": "queueRoutingLoop",
    "5.6.0": "queueContentFormat",
    "5.4.7": "queueExpired",
  };
  type Entry = {
    id: number;
    sender: string;
    recipient: string;
    state: "pending" | "sending" | "delivered" | "failed" | "cancelled";
    attempts: number;
    created: number;
    last_attempt_at: number | null;
    due: number;
    expires: number;
    failure_notice: {state:"pending" | "delivered"} | {state:"deferred"; retry_at:number} | null;
    failure_status: string | null;
    last_code: number | null;
    last_temporary_status?: string;
  };
  type Counts = Record<Entry["state"], number>;
  export type QueuePage = { items: Entry[]; next: number | null; counts: Counts };
  /** 한 쪽(25건)과, 같은 수신자·도메인 조건의 상태별 건수를 함께 읽는다. */
  export async function readQueue(after = 0, state = "", recipient = "", domain = "") {
    const filter = new URLSearchParams();
    if (recipient) filter.set("recipient", recipient);
    if (domain) filter.set("domain", domain);
    const query = new URLSearchParams(filter);
    query.set("limit", "25");
    query.set("after", String(after));
    if (state) query.set("state", state);
    return api<QueuePage>("account/queue?" + query);
  }
</script>

<script lang="ts">
  import Field from "../design/DesignTextField.svelte";
  import ButtonGroup from "../design/DesignButtonGroup.svelte";
  import Button from "../design/DesignButton.svelte";
  import Badge from "../design/DesignBadge.svelte";
  import Card from "../design/DesignCard.svelte";
  import DomainDropdown from "../domains/DomainDropdown.svelte";
  import type { IconName } from "../design/DesignIcon.svelte";
  import PageTitle from "../design/Widgets/PageTitle.svelte";
  import Dropdown from "../design/DesignDropdownButton.svelte";
  import BottomSheet from "../design/Widgets/BottomSheet.svelte";
  import { onMount, untrack } from "svelte";
  let {
    initial,
    t,
    lang,
    busy,
    act,
  }: {
    initial: QueuePage;
    t: (key: string) => string;
    lang: string;
    busy: boolean;
    act: (action: () => Promise<void>) => Promise<void>;
  } = $props();
  let page = $state(untrack(() => initial)),
    cursors = $state([0]),
    notice = $state("");
  let stateFilter = $state("");
  let recipientInput = $state(""), recipientFilter = $state("");
  let domainFilter = $state(""), domains = $state<{ id: number; name: string }[]>([]);
  /** 자세히 보는 항목(시트). 목록이 바뀌면 새 목록의 같은 항목으로 바꾼다. */
  let openId = $state<number | null>(null), sheetOpen = $state(false);
  const opened = $derived(page.items.find((entry) => entry.id === openId) ?? null);
  function showDetails(id: number) {
    openId = id;
    sheetOpen = true;
  }
  const STATES = ["pending", "sending", "delivered", "failed", "cancelled"] as const;
  const total = $derived(STATES.reduce((sum, state) => sum + page.counts[state], 0));
  const count = (n: number) => n.toLocaleString(lang);
  const stateOptions = $derived([{ value: "", name: t("queueAll") + " · " + count(total) },
    ...STATES.map((value) => ({ value, name: t("queueShort_" + value) + " · " + count(page.counts[value]) }))]);
  const domainOptions = $derived([{ value: "", name: t("queueAllDomains") },
    ...domains.map((domain) => ({ value: String(domain.id), name: domain.name }))]);
  const tones = {pending:"warning", sending:"active", delivered:"success", failed:"danger", cancelled:"neutral"} as const;
  const icons: Record<Entry["state"], IconName> = {pending:"clock", sending:"send", delivered:"check", failed:"close", cancelled:"check"};
  const PAGE_SIZE = 25;
  onMount(() => {
    // 도메인 필터의 선택지. 읽지 못해도 목록은 그대로 쓴다.
    api<{ items: { id: number; name: string }[] }>("domains?limit=200").then((result) => (domains = result.items), () => {});
  });
  async function navigate(history: number[], state = stateFilter, recipient = recipientFilter, domain = domainFilter) {
    const result = await readQueue(history[history.length - 1], state, recipient, domain);
    recipientFilter = recipient;
    stateFilter = state;
    domainFilter = domain;
    cursors = history;
    page = result;
    notice = "";
  }
  async function change(entry: Entry, action: "retry" | "cancel") {
    if (
      action === "cancel" &&
      !window.confirm(
        t("queueConfirm").replace("{recipient}", () => entry.recipient),
      )
    )
      return;
    // 결과 알림이 보이도록 상세 시트를 닫는다.
    sheetOpen = false;
    notice = "";
    let outcome = action === "retry" ? "queueRetried" : "queueCancelled";
    try {
      await api("account/queue/" + entry.id + "/" + action, "POST");
    } catch (e) {
      if (!(e instanceof ApiError && e.status === 404)) throw e;
      outcome = "queueChanged";
    }
    await navigate(cursors);
    notice = outcome;
  }
  const time = (seconds: number) => new Date(seconds * 1000).toLocaleString(lang, { dateStyle: "short", timeStyle: "short" });
  /** 다음 시도까지 남은 시간을 '3분 뒤'처럼 말한다. 이미 지났으면 곧 시도한다고 쓴다. */
  function until(seconds: number) {
    const left = seconds - Date.now() / 1000;
    if (left <= 30) return t("queueDueNow");
    const format = new Intl.RelativeTimeFormat(lang, { numeric: "auto" });
    if (left < 3600) return format.format(Math.round(left / 60), "minute");
    if (left < 86400) return format.format(Math.round(left / 3600), "hour");
    return format.format(Math.round(left / 86400), "day");
  }
  /** 상태 아래 한 줄 사유. 실패는 수신 서버 응답의 뜻, 대기는 일시 오류의 뜻이 있으면 그것을 쓴다. */
  function reason(entry: Entry) {
    if (entry.state === "failed" && entry.last_code === 550 && entry.failure_status === "5.7.2" &&
        entry.recipient.toLowerCase().endsWith("@naver.com")) return t("queueNaverAuthentication");
    const label = entry.failure_status ? failureLabels[entry.failure_status] : undefined;
    if (entry.state === "failed") return t(label ?? "queuePermanent");
    if (entry.state === "pending" && label) return t(label);
    return t("queueReason_" + entry.state);
  }
  /** 좁은 화면 요약 줄의 짧은 사유. 실패는 수신 서버 응답 코드, 그 밖은 상태별 짧은 말이다. */
  function shortReason(entry: Entry) {
    if (entry.state === "failed" && entry.last_code !== null) return [entry.last_code, entry.failure_status].filter(Boolean).join(" ");
    if (entry.state === "failed") return reason(entry);
    return t("queueReason_" + entry.state);
  }
  function next(entry: Entry) {
    if (entry.state === "pending") return until(entry.due);
    if (entry.state === "sending") return t("queueInProgress");
    if (entry.state === "failed") return t("queueNoRetry");
    return "—";
  }
  const first = $derived((cursors.length - 1) * PAGE_SIZE + 1);
  const shown = $derived(stateFilter ? page.counts[stateFilter as Entry["state"]] : total);
  const range = $derived(t("queueTotalRange").replace("{total}", count(shown))
    .replace("{from}", count(first)).replace("{to}", count(first + page.items.length - 1)));
</script>

{#snippet actions(entry: Entry)}
  {#if entry.state === "pending" || entry.state === "failed"}
    <ButtonGroup borderless label={t("mailQueue")}>
      <Button variant="plain" size="small" disabled={busy} onclick={() => act(() => change(entry, "retry"))}>{t("queueRetryNow")}</Button>
      <Button variant="plain" size="small" destructive disabled={busy} onclick={() => act(() => change(entry, "cancel"))}>{t("queueCancelShort")}</Button>
    </ButtonGroup>
  {/if}
{/snippet}

<div class="page">
  <PageTitle icon="queue" title={t("mailQueue")}/>
  {#if notice}<div role="status">{t(notice)}</div>{/if}
  <Card flush borderless plainOnCompact>
    <div class="filters">
      <span class="domain">
        <DomainDropdown compactIcon="domains" size="medium" label={t("queueDomainFilter")} options={domainOptions} selected={domainFilter} disabled={busy}
          change={(domain) => act(() => navigate([0], stateFilter, recipientFilter, domain))} />
      </span>
        <Dropdown compactIcon="rules" label={t("queueStateFilter")} options={stateOptions} selected={stateFilter} disabled={busy}
        change={state => act(() => navigate([0], state))} />
      <form class="search" role="search" onsubmit={(e) => { e.preventDefault(); void act(() => navigate([0], stateFilter, recipientInput.trim())); }}>
        <Field label={t("queueRecipientFilter")} hideLabel leadingIcon="search" type="search"
          placeholder={t("queueSearchPlaceholder")} required={false} bind:value={recipientInput} disabled={busy} />
      </form>
    </div>
    {#if !page.items.length}
      <p class="empty">{t(stateFilter || recipientFilter || domainFilter ? "queueNoMatches" : "queueEmpty")}</p>
    {:else}
      <div class="table">
        <div class="columns" aria-hidden="true">
          <span>{t("queueColumnRecipient")}</span><span>{t("queueColumnStatus")}</span>
          <span>{t("queueTries")}</span><span>{t("queueDue")}</span><span class="end">{t("queueColumnActions")}</span>
        </div>
        {#each page.items as entry (entry.id)}
          <section class="entry" aria-label={entry.recipient}>
            <h2><button type="button" class="open" aria-haspopup="dialog" onclick={() => showDetails(entry.id)}>{entry.recipient}</button></h2>
            <div class="sub meta">{t("queueSender")} {entry.sender} · {time(entry.created)}</div>
            {#if entry.state === "failed"}
              <button type="button" class="badge failure" aria-haspopup="dialog" onclick={() => showDetails(entry.id)}>
                <Badge tone="danger" icon={icons.failed}>{t("queueShort_failed")}</Badge>
              </button>
            {:else}
            <span class="badge"><Badge tone={tones[entry.state]} icon={icons[entry.state]}>{t("queueShort_" + entry.state)}</Badge></span>
            <div class="sub reason">{reason(entry)}</div>
            {/if}
            <div class="tries"><span class="number">{count(entry.attempts)}</span></div>
            <div class="next" title={entry.state === "pending" ? time(entry.due) : undefined}>{next(entry)}</div>
            <div class="summary">{shortReason(entry)} · {t("queueTriesCount").replace("{n}", count(entry.attempts))} · {next(entry)}</div>
            <div class="ops">{@render actions(entry)}</div>
          </section>
        {/each}
      </div>
    {/if}
    {#snippet footer()}
      <span class="pager">
        {#if page.items.length}<span>{range}</span>{/if}
        <Button variant="secondary" size="small" disabled={busy || cursors.length <= 1}
          onclick={() => act(() => navigate(cursors.slice(0, -1)))}>{t("queuePreviousShort")}</Button>
        <Button variant="secondary" size="small" disabled={busy || page.next === null}
          onclick={() => act(() => navigate([...cursors, page.next!]))}>{t("queueNextShort")}</Button>
      </span>
    {/snippet}
  </Card>
</div>

{#if opened}
  {@const entry = opened}
  <BottomSheet centered bind:open={sheetOpen} label={t("queueDetails").replace("{recipient}", entry.recipient)} closeLabel={t("closeMenu")}>
    {#snippet header()}<span class="sheet-title">{entry.recipient}</span>{/snippet}
    <div class="details">
      <Badge tone={tones[entry.state]} icon={icons[entry.state]}>{t("queueShort_" + entry.state)}</Badge>
      <div class="detail-frame">
        <table aria-label={t("queueDetails").replace("{recipient}", entry.recipient)}><tbody>
        <tr><th scope="row">{t("queueReason")}</th><td>{reason(entry)}</td></tr>
        <tr><th scope="row">{t("queueSender")}</th><td class="mono">{entry.sender}</td></tr>
        <tr><th scope="row">{t("queueAcceptedAt")}</th><td>{time(entry.created)}</td></tr>
        <tr><th scope="row">{t("queueAttempts")}</th><td>{count(entry.attempts)}</td></tr>
        <tr><th scope="row">{t("queueDue")}</th><td>{next(entry)}{entry.state === "pending" ? " · " + time(entry.due) : ""}</td></tr>
        {#if entry.state === "pending"}<tr><th scope="row">{t("queueExpires")}</th><td>{time(entry.expires)}</td></tr>{/if}
        {#if entry.last_attempt_at != null}<tr><th scope="row">{t("queueLastAttempt")}</th><td>{time(entry.last_attempt_at)}</td></tr>{/if}
        {#if entry.last_code !== null}
          {@const detail = entry.last_temporary_status ?? (entry.failure_status === "5.0.0" || entry.failure_status === "5.4.7" ? null : entry.failure_status)}
          <tr><th scope="row">{t("queueCode")}</th><td class="mono">{entry.last_code}{detail ? " " + detail : ""}</td></tr>
        {:else if entry.state === "failed" && entry.failure_status}
          <tr><th scope="row">{t("queueCode")}</th><td class="mono">{entry.failure_status}</td></tr>
        {/if}
        {#if entry.failure_notice}
          <tr><th scope="row">{t("queueNotice")}</th><td>{t("queueNotice_" + entry.failure_notice.state)}{#if entry.failure_notice.state === "deferred"}<br />{t("queueNoticeRetry")} · {time(entry.failure_notice.retry_at)}{/if}</td></tr>
        {/if}
        </tbody></table>
      </div>
      {#if entry.state === "pending" || entry.state === "failed"}<div class="sheet-ops">{@render actions(entry)}</div>{/if}
    </div>
  </BottomSheet>
{/if}

<style>
  .filters {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-sm);
    min-width: 0;
    padding: var(--space-lg) var(--space-xl);
    border-bottom: var(--size-border) solid var(--color-divider);
  }
  .filters > .domain, .filters > :global(.DesignDropdownButton) {
    flex: 1 1 calc(var(--space-xxxl) * 4);
    min-width: 0;
  }
  .domain :global(.DesignDropdownButton) { min-width: 0; }
  .search { flex: 2 1 calc(var(--space-xxxl) * 5); min-width: 0; }
  .empty {
    margin: 0;
    padding: var(--space-xxl) var(--space-xl);
    text-align: center;
  }
  /* 넓은 화면은 다섯 칸 표다. 열 머리는 화면에만 보이고, 각 행은 수신자 이름의 구역(region)이다. */
  .table {
    display: grid;
    min-width: 0;
  }
  .columns,
  .entry {
    display: grid;
    grid-template-columns: minmax(0, 3fr) minmax(0, 2fr) var(--space-xxxl) minmax(0, 2fr) calc(var(--space-xxxl) * 4);
    column-gap: var(--space-md);
    padding-inline: var(--space-xl);
  }
  .columns {
    padding-block: var(--space-md);
    color: var(--color-text-secondary);
    font-size: var(--text-caption-size);
    line-height: var(--text-caption-line);
  }
  .end {
    text-align: end;
  }
  /* 행 안 배치: 1열은 수신자 위·보낸 사람 아래, 2열은 배지 위·사유 아래, 나머지 열은 두 줄을 차지하고 세로 가운데다. */
  .entry {
    grid-template-rows: auto auto;
    align-items: center;
    row-gap: var(--space-xs);
    padding-block: var(--space-md);
    border-top: var(--size-border) solid var(--color-divider);
  }
  h2 {
    grid-area: 1 / 1;
    min-width: 0;
    margin: 0;
    font-size: var(--text-body-size);
    line-height: var(--text-body-line);
  }
  .open {
    display: block;
    max-width: 100%;
    padding: 0;
    border: 0;
    background: none;
    color: var(--color-text);
    font: inherit;
    font-family: var(--font-family-mono);
    font-weight: var(--text-body-bold-weight);
    text-align: start;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    cursor: pointer;
  }
  @media (hover: hover) {
    .open:hover {
      text-decoration: underline;
    }
  }
  .meta {
    grid-area: 2 / 1;
    align-self: start;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .badge {
    grid-area: 1 / 2;
  }
  .failure { position: relative; display: inline-grid; grid-row: 1 / 3; place-self: center; place-items: center; padding: 0; border: 0; background: transparent; font: inherit; cursor: pointer; }
  .reason {
    grid-area: 2 / 2;
    align-self: start;
    word-break: keep-all;
  }
  .tries {
    grid-area: 1 / 3 / 3;
    font-family: var(--font-family-mono);
  }
  .next {
    grid-area: 1 / 4 / 3;
    color: var(--color-text-secondary);
  }
  .ops {
    grid-area: 1 / 5 / 3;
    display: flex;
    justify-content: flex-end;
    gap: var(--space-xs);
  }
  .summary {
    display: none;
  }
  .sub {
    color: var(--color-text-secondary);
    font-size: var(--text-caption-size);
    line-height: var(--text-caption-line);
  }
  .pager {
    display: flex;
    gap: var(--space-sm);
    width: 100%;
    align-items: center;
    justify-content: center;
    flex-wrap: wrap;
  }
  .sheet-title {
    overflow: hidden;
    text-overflow: ellipsis;
    font-family: var(--font-family-mono);
  }
  .details {
    display: grid;
    justify-items: start;
    gap: var(--space-md);
    padding-bottom: var(--space-sm);
  }
  .details > :global(.DesignBadge.danger) { place-self: center; }
  .detail-frame {
    width: 100%;
    overflow: hidden;
    border: var(--size-border) solid var(--color-divider);
    border-radius: var(--radius-lg);
  }
  .detail-frame table { width: 100%; border-collapse: collapse; table-layout: fixed; }
  .detail-frame th, .detail-frame td {
    padding: var(--space-sm) var(--space-md);
    text-align: start;
    vertical-align: top;
    overflow-wrap: anywhere;
  }
  .detail-frame th {
    width: 32%;
    background: var(--color-surface);
    color: var(--color-text-secondary);
    font-weight: var(--text-body-bold-weight);
  }
  .detail-frame tr + tr { border-top: var(--size-border) solid var(--color-divider); }
  .mono {
    font-family: var(--font-family-mono);
  }
  .sheet-ops {
    justify-self: end;
    display: flex;
    gap: var(--space-sm);
  }
  /* 좁은 화면은 행마다 작은 카드다. 첫 줄은 수신자와 상태, 그 아래는 요약 한 줄. 카드 어디를 눌러도 자세히 본다. */
  @media (max-width: 1024px) {
    .columns {
      display: none;
    }
    .table {
      gap: var(--space-sm);
      padding: var(--space-lg) var(--space-xl);
    }
    .entry {
      position: relative;
      grid-template-columns: minmax(0, 1fr) auto;
      grid-template-rows: none;
      gap: var(--space-xs) var(--space-sm);
      padding: var(--space-md) var(--space-lg);
      border: var(--size-rim) solid transparent;
      border-radius: var(--radius-xl);
      background: var(--glass-fill);
      box-shadow: var(--glass-shadow-flat);
    }
    h2 {
      grid-area: 1 / 1;
    }
    .open::after {
      content: "";
      position: absolute;
      inset: 0;
      border-radius: inherit;
    }
    .open:focus-visible {
      outline: 0;
    }
    .entry:has(.open:focus-visible) {
      outline: var(--size-focus-ring) solid var(--color-focus);
    }
    .badge {
      grid-area: 1 / 2;
    }
    .badge :global(.DesignIcon) {
      display: none;
    }
    .summary {
      display: block;
      grid-area: 2 / 1 / 3 / 3;
      color: var(--color-text-secondary);
      font-size: var(--text-caption-size);
      line-height: var(--text-caption-line);
      word-break: keep-all;
    }
    .meta,
    .reason,
    .tries,
    .next,
    .ops {
      display: none;
    }
  }
  @media (max-width: 600px) {
    .filters {
      padding: 0 0 var(--space-md);
      border-bottom: 0;
    }
    .filters > .domain, .filters > :global(.DesignDropdownButton) { flex: 0 0 var(--size-hit-touch); }
    .table {
      padding: 0;
    }
    .empty {
      padding-inline: 0;
    }
  }
</style>
