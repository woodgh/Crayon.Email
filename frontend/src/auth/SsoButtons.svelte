<script lang="ts">
  import { onMount } from "svelte";
  import { api } from "../services/api";
  import Button from "../design/DesignButton.svelte";
  import Dialog from "../design/DesignDialog.svelte";
  let chooser: Dialog;
  const brands = ["google", "github"] as const;
  type Provider = { id: number; name: string; brand?: typeof brands[number] };
  let { t, busy }: { t: (key: string) => string; busy: boolean } = $props();
  let providers = $state<Provider[]>([]);
  const otherProviders = $derived(providers.filter(item => !item.brand || item !== providers.find(first => first.brand === item.brand)));
  onMount(() => {
    api<Provider[]>("sso").then(list => providers = list, () => {});
  });
  function start(provider: Provider | undefined) {
    if (provider) location.assign("/api/sso/" + provider.id + "/start");
  }
</script>

<div class="SsoButtons">
  <p class="or"><span>{t("signInOr")}</span></p>
  {#each brands as brand}
    {@const provider = providers.find(item => item.brand === brand)}
    <Button variant="secondary" size="large" width="fill" icon={brand} disabled={busy || !provider}
      onclick={() => start(provider)}>{t(brand === "google" ? "googleLoginTitle" : "githubLoginTitle")}</Button>
  {/each}
  <Button variant="secondary" size="large" width="fill" icon="security" disabled={busy || !otherProviders.length}
    onclick={() => otherProviders.length === 1 ? start(otherProviders[0]) : chooser.open()}>{t("ssoLoginTitle")}</Button>
  <Dialog compact bind:this={chooser} label={t("ssoLoginTitle")} doneLabel={t("closeMenu")}>
    {#each otherProviders as provider (provider.id)}
      <Button variant="secondary" width="fill" onclick={() => start(provider)}>{provider.name}</Button>
    {/each}
  </Dialog>
</div>

<style>
  .SsoButtons {
    display: grid;
    gap: var(--space-sm);
  }
  .or {
    display: flex;
    align-items: center;
    gap: var(--space-sm);
    margin: 0;
    color: var(--color-text-secondary);
    font-size: var(--text-caption-size);
  }
  .or::before,
  .or::after {
    content: "";
    flex: 1;
    height: var(--size-border);
    background: var(--color-divider);
  }
</style>
