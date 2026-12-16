<script lang="ts">
  import DomainClaim from "../domains/DomainClaim.svelte";
  let claimSecret = $state("");
  import { formatBytes } from "../services/format";
  import { untrack } from "svelte";
  import Button from "../design/DesignButton.svelte";
  import Field from "../design/DesignTextField.svelte";
  import { refreshFavicon } from "./favicon";
  import { api } from "../services/api";
  import type { DomainSummary } from "../services/domain-directory";

  let { domain, serverAdmin, lang, t, busy, act, saved }: {
    serverAdmin: boolean;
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
  type ProfileField = "name" | "description";
  let confirmed = $state<Partial<Record<ProfileField, boolean>>>({});
  function changed(field: ProfileField) {
    return field === "name" ? normalized !== domain.name : description.trim() !== domain.description;
  }
  async function save(field: ProfileField) {
    if (!changed(field) || (field === "name" && !normalized)) return;
    if (field === "name" && !window.confirm(t("domainRenameImpact").replace("{domain}", normalized))) return;
    const nextName = field === "name" ? normalized : domain.name;
    const nextDescription = field === "description" ? description.trim() : domain.description;
    await api("domains/" + domain.id, "PUT", {claim_secret: claimSecret, previous: domain.name, name: nextName, description: nextDescription});
    if (field === "name") name = nextName;
    else description = nextDescription;
    confirmed[field] = true;
    await saved();
  }
</script>

{#snippet editor(field: ProfileField)}
  <form onsubmit={event => { event.preventDefault(); if (!busy) void act(() => save(field)); }}>
    <Field label={t(field === "name" ? "domainName" : "domainDescription")}
      bind:value={() => field === "name" ? name : description, value => {
        confirmed[field] = false;
        if (field === "name") name = value;
        else description = value;
      }} required={field === "name"} disabled={busy}>
      {#snippet suffix()}
        {#if changed(field) || confirmed[field]}
          <span class="confirm"><Button type="submit" variant="plain" size="small" icon="check"
            label={t("saveDomainProfile")} disabled={busy || !changed(field)}/></span>
        {/if}
        {#if field === "name"}
          <Button type="button" icon="refresh" label={t("refreshFavicon")} variant="plain" size="small"
            disabled={busy || changed(field)} onclick={() => act(() => refreshFavicon(domain.id))}/>
        {/if}
      {/snippet}
    </Field>
  </form>
{/snippet}
  <table class="facts" aria-label={t("domainStatus")}>
      <tbody>
        <tr>
          <td colspan="2" class="editable">
            {@render editor("name")}
            {#if !serverAdmin && changed("name")}<DomainClaim domain={normalized} {t} bind:secret={claimSecret}/>{/if}
          </td>
        </tr>
        <tr>
          <td colspan="2" class="editable">
            {@render editor("description")}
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
<style>
  .confirm :global(.DesignButton) { color: var(--color-success); }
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
    text-align: start;
    padding-block: var(--space-sm);
  }
  .missing { color: var(--color-warning); }
</style>
