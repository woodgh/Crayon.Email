<script lang="ts">
  import HeadingLabel from "../design/Widgets/HeadingLabel.svelte";
  import CloudflareConnect from "./CloudflareConnect.svelte";
  import DomainProfileForm from "./DomainProfileForm.svelte";
  import Card from "../design/DesignCard.svelte";
  import Badge from "../design/DesignBadge.svelte";
  import { createSectionLoader, setSectionLoader } from "./section-loader";
  import type { Snippet } from "svelte";
  import DeletionButton from "./DeletionButton.svelte";
  import ActivationButton from "./ActivationButton.svelte";
  import type { DomainSummary } from "../services/domain-directory";

  let { domain = $bindable(), serverAdmin, lang, t, busy, act, refresh, saved, startDns, children }: {
    serverAdmin: boolean;
    domain: DomainSummary;
    lang: string;
    t: (key: string) => string;
    busy: boolean;
    startDns: () => boolean;
    saved: () => Promise<void>;
    refresh: () => Promise<void>;
    act: (fn: () => Promise<void>) => Promise<void>;
    children: Snippet;
  } = $props();
  import DangerZone from "../design/Widgets/DangerZone.svelte";
  setSectionLoader(createSectionLoader());
</script>

<div class="DomainOverview">
  <Card icon="domains" title={t("domainStatus")}>
    {#snippet actions()}
      {#if !domain.active}<Badge tone="danger">{t("inactive")}</Badge>{/if}
    {/snippet}
    {#key domain.id}
      <CloudflareConnect name={domain.name} {startDns} {t} domain={domain.id}/>
      <DomainProfileForm {serverAdmin} {lang} {domain} {t} {busy} {act} {saved}/>
    {/key}

  </Card>
  {@render children()}
  <DangerZone title={t("domainDangerZone")}>
      <div class="danger-row">
        <div>
          <h3>{t(domain.active ? "actionDisable" : "actionEnable")}</h3>
          <p>{t(domain.active ? "domainDisableImpact" : "domainEnableImpact")}</p>
        </div>
        <ActivationButton scope="domains" id={domain.id} name={domain.name} bind:active={domain.active} {t} {busy} {act}/>
      </div>
      <div class="danger-row">
        <div>
          <h3>{t("actionDelete")}</h3>
          <p>{t("domainRemovalImpact").replace("{count}", domain.account_count.toLocaleString(lang))}</p>
        </div>
        <DeletionButton scope="domains" id={domain.id} name={domain.name} accountCount={domain.account_count} membership={domain.membership} {busy} {act} {t} {refresh}/>
      </div>
  </DangerZone>
</div>

<style>
  .DomainOverview {
    display: grid;
    gap: var(--space-xl);
    min-width: 0;
  }
  .danger-row h3 { margin: 0; font-size: var(--text-body-size); }
  .danger-row p { margin: var(--space-xs) 0 0; color: var(--color-text-secondary); }
  .danger-row {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    align-items: center;
    gap: var(--space-lg);
    padding: var(--space-lg);
  }
  .danger-row + .danger-row { border-top: var(--size-border) solid var(--color-divider); }
  @media (max-width: 600px) {
    .danger-row { grid-template-columns: minmax(0, 1fr); gap: var(--space-sm); }
    .danger-row > :global(button) { justify-self: end; }
  }
</style>
