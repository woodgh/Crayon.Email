<script lang="ts">
  import HeadingLabel from "../design/Widgets/HeadingLabel.svelte";
  import DomainProfileForm from "./DomainProfileForm.svelte";
  import Card from "../design/DesignCard.svelte";
  import Badge from "../design/DesignBadge.svelte";
  import { createSectionLoader, setSectionLoader } from "./section-loader";
  import type { Snippet } from "svelte";
  import DeletionButton from "./DeletionButton.svelte";
  import ActivationButton from "./ActivationButton.svelte";
  import type { DomainSummary } from "../services/domain-directory";

  let { domain = $bindable(), lang, t, busy, act, refresh, saved, children }: {
    domain: DomainSummary;
    lang: string;
    t: (key: string) => string;
    busy: boolean;
    saved: () => Promise<void>;
    refresh: () => Promise<void>;
    act: (fn: () => Promise<void>) => Promise<void>;
    children: Snippet;
  } = $props();
  const dangerTitle = $props.id();
  setSectionLoader(createSectionLoader());
</script>

<div class="DomainOverview">
  <Card icon="domains" title={t("domainStatus")}>
    {#snippet actions()}
      {#if !domain.active}<Badge tone="danger">{t("inactive")}</Badge>{/if}
    {/snippet}
    {#key domain.id}
      <DomainProfileForm {lang} {domain} {t} {busy} {act} {saved}/>
    {/key}

  </Card>
  {@render children()}
  <section class="danger" aria-labelledby={dangerTitle}>
    <div class="danger-box">
      <h2 id={dangerTitle}><HeadingLabel icon="warning" text={t("domainDangerZone")}/></h2>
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
    </div>
  </section>
</div>

<style>
  .DomainOverview {
    display: grid;
    gap: var(--space-xl);
    min-width: 0;
  }
  .danger { display: grid; gap: var(--space-md); }
  .danger h2, .danger h3, .danger p { margin: 0; }
  .danger h2 { padding: var(--space-lg) var(--space-lg) 0; color: var(--color-danger); font-size: var(--text-title-size); }
  .danger h3 { font-size: var(--text-body-size); }
  .danger p { margin-top: var(--space-xs); color: var(--color-text-secondary); }
  .danger-box {
    border: var(--size-border) solid var(--color-danger);
    border-radius: var(--radius-lg);
    background: var(--color-surface-raised);
  }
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
