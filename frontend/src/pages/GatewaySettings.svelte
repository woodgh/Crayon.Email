<script lang="ts">
  import { onMount } from "svelte";
  import { api, savedSecret } from "../services/api";
  import Button from "../design/DesignButton.svelte";
  import Password from "../design/DesignPasswordField.svelte";
  import Card from "../design/DesignCard.svelte";

  let { t, busy, act }: { t: (key: string) => string; busy: boolean; act: (fn: () => Promise<void>) => Promise<void> } = $props();
  let status = $state<{ready: boolean; environment: boolean; configured: boolean}>();
  let token = $state("");
  async function load() { status = await api("system/cloud-gateway"); }
  onMount(() => { void load().catch(() => act(load)); });
  async function reveal() {
    let value: string | undefined;
    await act(async () => { value = await savedSecret("system/cloud-gateway"); });
    return value;
  }
  async function save() {
    await api("system/cloud-gateway", "PUT", {token: token.trim()});
    token = "";
    await load();
  }
</script>

<Card icon="google" title={t("gatewayTitle")}>
  {#if status}
    <p role="status">{t(status.ready ? "gatewayConnected" : status.configured ? "gatewayPending" : "polarNotConfigured")}</p>
    {#if !status.environment}
      <form onsubmit={(event) => { event.preventDefault(); void act(save); }}>
        <Password loadSaved={status?.configured ? reveal : undefined} label={t("gatewayToken")} show={t("showToken")} hide={t("hideToken")} bind:value={token} autocomplete="new-password" disabled={busy}/>
        <Button type="submit" disabled={busy || token.trim().length < 32}>{t("gatewayConnect")}</Button>
      </form>
    {/if}
  {/if}
</Card>
