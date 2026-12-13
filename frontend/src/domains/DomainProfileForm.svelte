<script lang="ts">
  import { formatBytes } from "../services/format";
  import { untrack } from "svelte";
  import Button from "../design/DesignButton.svelte";
  import Field from "../design/DesignTextField.svelte";
  import { api } from "../services/api";
  import type { DomainSummary } from "../services/domain-directory";

  let { domain, lang, t, busy, act, saved }: {
    domain: DomainSummary;
    lang: string;
    t: (key: string) => string;
    busy: boolean;
    act: (fn: () => Promise<void>) => Promise<void>;
    saved: () => Promise<void>;
  } = $props();
  let name = $state(untrack(() => domain.name));
  let description = $state(untrack(() => domain.description));
  const normalized = $derived(name.trim().toLowerCase().replace(/\.+$/, ""));
  const renaming = $derived(normalized !== domain.name);

  async function save() {
    if (renaming && !window.confirm(t("domainRenameImpact").replace("{domain}", normalized))) return;
    await api("domains/" + domain.id, "PUT", {previous: domain.name, name: normalized, description});
    await saved();
  }
</script>

<form onsubmit={event => { event.preventDefault(); void act(save); }}>
  <table class="facts" aria-label={t("domainStatus")}>
      <tbody>
        <tr>
          <th scope="row">{t("domainName")}</th>
          <td class="editable domain-name"><Field compact hideLabel label={t("domainName")} bind:value={name} disabled={busy}/></td>
        </tr>
        <tr>
          <td colspan="2" class="editable description">
            <Field compact label={t("domainDescription")} bind:value={description} required={false} disabled={busy}/>
          </td>
        </tr>
        <tr><th scope="row">{t("dnsHost")}</th><td class:missing={!domain.mail_hostname}>{domain.mail_hostname || t("clientHostMissing")}</td></tr>
        <tr><th scope="row">{t("dnsOwnership")}</th><td class:missing={domain.ownership_verified_at === null}>
          {#if domain.ownership_verified_at !== null}{t("dnsLastOwnership")} · {new Date(domain.ownership_verified_at * 1000).toLocaleString(lang)}{:else}{t("ownershipUnverified")}{/if}
        </td></tr>
        <tr><th scope="row">{t("accounts")}</th><td>{domain.account_count.toLocaleString(lang)}</td></tr>
        <tr><th scope="row">{t("overviewMailbox")}</th><td>{formatBytes(domain.used, lang)}</td></tr>
        <tr><th scope="row">{t("limitsToday")}</th><td>{domain.sent_today.toLocaleString(lang)}</td></tr>
      </tbody>
    </table>
  <div><Button type="submit" variant="plain" disabled={busy || !normalized || (!renaming && description.trim() === domain.description)}>{t("saveDomainProfile")}</Button></div>
</form>

<style>
  form { display: grid; gap: var(--space-md);  }
  form > div { justify-self: end; }
  .facts {
    width: 100%;
    table-layout: fixed;
    border-collapse: collapse;
    font-size: var(--text-body-size);
    line-height: var(--text-body-line);
  }
  .facts th, .facts td {
    vertical-align: middle;
    padding-block: var(--space-md);
    overflow-wrap: anywhere;
  }
  .facts th {
    padding-inline-end: var(--space-md);
    text-align: start;
    font-weight: inherit;
    color: var(--color-text-secondary);
  }
  .facts td {
    text-align: end;
    font-variant-numeric: tabular-nums;
  }
  .facts tr + tr { border-top: var(--size-border) solid var(--color-divider); }
  .facts tr:first-child > * { padding-top: 0; }
  .facts tr:last-child > * { padding-bottom: 0; }
  .facts td.editable {
    --control-height: var(--input-small-height);
    --input-border-width: 0px;
    padding-block: 0;
  }
  .facts td.description { padding-block: var(--space-sm); }
  .description :global(label) {
    text-align: start;
    color: var(--color-text-secondary);
    font-weight: inherit;
  }
  .domain-name :global(.field) {
    max-inline-size: 24ch;
    margin-inline-start: auto;
  }
  .domain-name :global(input) { text-align: center; }
  .description :global(.input-control),
  .description :global(input) { padding-inline-start: 0; }
  .description :global(input) { text-align: start; }
  .missing { color: var(--color-warning); }
</style>
