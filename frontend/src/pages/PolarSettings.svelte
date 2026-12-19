<script lang="ts">
  import { onMount } from "svelte";
  import { api, savedSecret } from "../services/api";
  import Button from "../design/DesignButton.svelte";
  import Field from "../design/DesignTextField.svelte";
  import Password from "../design/DesignPasswordField.svelte";
  import Card from "../design/DesignCard.svelte";
  import Badge from "../design/DesignBadge.svelte";

  /** 서버 관리자가 Polar 결제 API 키와 상품 ID를 저장한다. 보기 버튼으로 저장된 토큰을 조회한다. */
  let { t, busy, act }: {
    t: (key: string) => string;
    busy: boolean;
    act: (fn: () => Promise<void>) => Promise<void>;
  } = $props();
  type View = { token_saved: boolean; product_id: string; from_environment: boolean };
  let view = $state<View | null>(null);
  let token = $state(""), product = $state(""), saved = $state(false);

  async function load() {
    view = await api<View>("system/billing");
    product = view.product_id;
  }
  onMount(() => { void load().catch(() => act(load)); });
  async function reveal() {
    let value: string | undefined;
    await act(async () => { value = await savedSecret("system/billing"); });
    return value;
  }
  async function save() {
    await api("system/billing", "PUT", { access_token: token.trim() || undefined, product_id: product.trim() });
    token = "";
    await load();
    saved = true;
    setTimeout(() => (saved = false), 2000);
  }
  async function clear() {
    if (!confirm(t("polarRemoveConfirm"))) return;
    await api("system/billing", "DELETE");
    token = "";
    await load();
  }
  const ready = $derived(!!product.trim() && (!!token.trim() || !!view?.token_saved));
</script>

<div class="PolarSettings">
  <Card icon="limits" title={t("polarTitle")}>
    <p class="lead">{t("polarHelp")}</p>
    {#if view}
      <div class="status">
        {#if view.token_saved}<Badge tone="success" icon="check">{t("polarConfigured")}</Badge>
        {:else if view.from_environment}<Badge>{t("polarFromEnvironment")}</Badge>
        {:else}<Badge tone="warning">{t("polarNotConfigured")}</Badge>{/if}
      </div>
      <form onsubmit={(e) => { e.preventDefault(); void act(save); }}>
        <Password loadSaved={view?.token_saved ? reveal : undefined} label="Access Token" show={t("showToken")} hide={t("hideToken")} bind:value={token}
          autocomplete="new-password" disabled={busy}
          hint={view.token_saved && !token ? t("storageTokenSaved") : undefined}/>
        <Field label="Product ID" bind:value={product} disabled={busy}/>
        <div class="actions">
          <Button type="submit" disabled={busy || !ready}>{t(saved ? "polarSaved" : "polarSave")}</Button>
          {#if view.token_saved}
            <Button variant="plain" destructive icon="trash" disabled={busy} onclick={() => act(clear)}>{t("polarRemove")}</Button>
          {/if}
        </div>
      </form>
    {/if}
  </Card>
</div>

<style>
  .PolarSettings, form {
    display: grid;
    gap: var(--space-md);
    min-width: 0;
    width: 100%;
  }
  .lead {
    margin: 0;
    color: var(--color-text-secondary);
  }
  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-sm);
  }
</style>
