<script lang="ts">
  import { onMount } from "svelte";
  import { api } from "../services/api";
  import Button from "../design/DesignButton.svelte";
  const brands = ["google", "github", "apple"] as const;
  type Provider = { id: number; name: string; brand?: typeof brands[number] };
  let { t, busy }: { t: (key: string) => string; busy: boolean } = $props();
  let providers = $state<Provider[]>([]);
  onMount(() => {
    api<Provider[]>("sso").then(list => providers = list, () => {});
  });
  function start(provider: Provider | undefined) {
    if (provider) location.assign("/api/auth/" + provider.id + "/start");
  }
</script>

<div class="SsoButtons">
  <p class="or"><span>{t("signInOr")}</span></p>
  {#each brands as brand}
    {@const provider = providers.find(item => item.brand === brand)}
    <Button variant="secondary" size="large" width="fill" icon={brand} disabled={busy || !provider}
      onclick={() => start(provider)}>{t(brand + "LoginTitle")}</Button>
  {/each}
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
