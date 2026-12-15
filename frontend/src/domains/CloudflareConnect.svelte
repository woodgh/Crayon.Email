<script lang="ts">
  import DesignMessage from "../design/DesignMessage.svelte";
  import { onMount } from "svelte";
  import { api, ApiError } from "../services/api";
  import Button from "../design/DesignButton.svelte";
  import Dialog from "../design/DesignDialog.svelte";
  import Password from "../design/DesignPasswordField.svelte";
  let { domain, t, startDns }: { startDns: () => boolean; domain: number; t: (key: string) => string } = $props();
  type Change = {type: string; name: string; before: string | null; after: string | null};
  let dialog: Dialog;
  let credential = $state(""), message = $state(""), busy = $state(false);
  let preview = $state<Change[] | null>(null);
  let approvalUrl = $state("");
  let manual = $state(false);
  async function begin() {
    if (busy) return;
    credential = "";
    preview = null;
    message = "";
    manual = false;
    approvalUrl = "";
    busy = true;
    dialog.open();
    try {
      const url = await api<string | null>("domains/" + domain + "/dns/domain-connect", "POST");
      if (url) approvalUrl = url;
      else manual = true;
    } catch (e) {
      message = e instanceof ApiError ? e.code : "network";
    } finally { busy = false; }
  }
  onMount(() => { if (startDns()) void begin(); });
  async function connect() {
    if (busy || !credential.trim()) return;
    busy = true;
    message = "";
    try {
      const applying = preview !== null;
      const changes = await api<Change[]>("domains/" + domain + "/dns/cloudflare", "POST", {credential, approved: preview});
      if (applying || changes.length === 0) {
        credential = "";
        message = "cfReady";
        dialog.close();
      } else preview = changes;
    } catch (e) {
      preview = null;
      message = e instanceof ApiError ? e.code : "network";
    } finally { busy = false; }
  }
</script>

<Button variant="secondary" icon="dns" disabled={busy} onclick={begin}>{t("cfConnect")}</Button>
{#if message === "cfReady"}<DesignMessage text={t(message)}/>{/if}
<Dialog bind:this={dialog} compact label={t("cfConnect")} doneLabel={t("closeMenu")}>
  {#if !manual}
    {#if busy}<p role="status">{t("loading")}</p>
    {:else if approvalUrl}<Button onclick={() => window.location.assign(approvalUrl)}>{t("cfConnect")}</Button>{/if}
  {:else if preview === null}
    <p>{t("cfTokenHelp")}</p>
    <Password label="Cloudflare API Token" show={t("showToken")} hide={t("hideToken")} bind:value={credential} disabled={busy} autocomplete="off"/>
  {:else}
    <p>{t("cfReview")}</p>
    <ul>{#each preview as change}
      <li><b>{change.type} · {change.name}</b><br/>{change.before ?? "—"} → {change.after ?? "—"}</li>
    {/each}</ul>
  {/if}
  {#if message && message !== "cfReady"}<DesignMessage error text={t(message)}/>{/if}
  {#if manual}<Button disabled={busy || !credential.trim()} onclick={connect}>{t(busy ? "loading" : preview === null ? "cfPreview" : "cfApply")}</Button>{/if}
</Dialog>

<style>
  li { overflow-wrap: anywhere; margin-bottom: var(--space-sm); }
</style>
