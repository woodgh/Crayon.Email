<script lang="ts">
  import { onMount } from "svelte";
  import { api } from "../services/api";
  import { cloudEnabled, cloudOrigin, googleAvailable } from "../services/cloudAuth";
  import Button from "../design/DesignButton.svelte";
  const brands = ["google", "github", "apple"] as const;
  type Provider = { id: number; name: string; brand?: typeof brands[number] };
  let { t, busy, googleOnly = false }: { googleOnly?: boolean; t: (key: string) => string; busy: boolean } = $props();
  let providers = $state<Provider[]>([]);
  onMount(() => {
    void (async () => {
      const hosted = cloudEnabled();
      const [legacy, cloud] = await Promise.all([
        googleOnly ? [] : api<Provider[]>("sso").catch(() => []),
        googleAvailable(),
      ]);
      providers = legacy.filter(p => !hosted || p.brand !== "google");
      if (cloud) {
        providers = [...providers, {id: 0, name: "Google", brand: "google"}];
      }
    })();
  });
  const available = $derived(brands.flatMap(brand => {
    const provider = providers.find(item => item.brand === brand);
    return provider ? [{ brand, provider }] : [];
  }));
  function start(provider: Provider) {
    location.assign(provider.id === 0 ? cloudOrigin + "/auth/google" : "/api/auth/" + provider.id + "/start");
  }
</script>

{#if available.length}
<div class="SsoButtons">
  <p class="or"><span>{t("signInOr")}</span></p>
  {#each available as { brand, provider } (provider.id)}
    <Button variant="secondary" size="large" width="fill" icon={brand} disabled={busy}
      onclick={() => start(provider)}>{t(brand + "LoginTitle")}</Button>
  {/each}
</div>
{/if}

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
