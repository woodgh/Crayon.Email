<script lang="ts">
  import DesignMessage from "../design/DesignMessage.svelte";
  import { onMount } from "svelte";
  import { api, ApiError } from "../services/api";
  import Button from "../design/DesignButton.svelte";
  import Dialog from "../design/DesignDialog.svelte";
  import Password from "../design/DesignPasswordField.svelte";
  import ManualConnection from "./ManualConnection.svelte";
  import DnsAuthority from "./DnsAuthority.svelte";
  let provider = $state("");
  let { name, domain, t, startDns }: { name:string; startDns: () => "receive" | "send" | null; domain: number; t: (key: string) => string } = $props();
  type Change = {type: string; name: string; before: string | null; after: string | null};
  let dialog: Dialog;
  let credential = $state(""), message = $state(""), busy = $state(false);
  let preview = $state<Change[] | null>(null);
  let sending = $state(false);
  let approvalUrl = $state("");

  async function begin(stage: "receive" | "send" = "receive") {
    if (busy) return;
    sending = stage === "send";
    credential = "";
    preview = null;
    message = "";

    approvalUrl = "";
    dialog.open();
  }
  $effect(() => {
    const id = domain;
    const stage = sending ? "send" : "receive";
    approvalUrl = "";
    preview = null;
    if (provider !== "Cloudflare") return;
    let active = true;
    api<string | null>("domains/" + id + "/dns/domain-connect?stage=" + stage, "POST")
      .then(url => { if (active) approvalUrl = url ?? ""; }).catch(() => {});
    return () => { active = false; };
  });
  onMount(() => { const stage = startDns(); if (stage) void begin(stage); });
  async function connect() {
    if (busy || !credential.trim()) return;
    busy = true;
    message = "";
    try {
      const applying = preview !== null;
      const changes = await api<Change[]>("domains/" + domain + "/dns/cloudflare", "POST", {credential, approved: preview, stage: sending ? "send" : "receive"});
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

<Button variant="secondary" icon="dns" disabled={busy} onclick={() => begin()}>{t("connectDomain")}</Button>
{#if message === "cfReady"}<DesignMessage text={t(message)}/>{/if}
<Dialog bind:this={dialog} compact label={t("connectDomain")} doneLabel={t("closeMenu")} ondismiss={() => {credential = ""; preview = null; provider = "";}}>
  <DnsAuthority {name} {t} bind:provider/>
  {#if provider && provider !== "Generic"}<p>{t((provider === "Gabia" || provider === "Porkbun" ? "dnsGuide" : "connectGuide") + provider)}</p>{/if}
  <ManualConnection {domain} {t} bind:sending/>
  {#if provider === "Cloudflare"}
    {#if approvalUrl}<Button onclick={() => window.location.assign(approvalUrl)}>{t("cfConnect")}</Button>{/if}
    <details><summary>{t("advancedSettings")}</summary>
    {#if preview === null}
    <p>{t("cfTokenHelp")}</p>
    <Password label="Cloudflare API Token" show={t("showToken")} hide={t("hideToken")} bind:value={credential} disabled={busy} autocomplete="off"/>
  {:else}
    <p>{t("cfReview")}</p>
    <ul>{#each preview as change}
      <li><b>{change.type} · {change.name}</b><br/>{change.before ?? "—"} → {change.after ?? "—"}</li>
    {/each}</ul>
  {/if}
  {#if message && message !== "cfReady"}<DesignMessage error text={t(message)}/>{/if}
  <Button disabled={busy || !credential.trim()} onclick={connect}>{t(busy ? "loading" : preview === null ? "cfPreview" : "cfApply")}</Button>
    </details>
  {/if}
</Dialog>

<style>
  li { overflow-wrap: anywhere; margin-bottom: var(--space-sm); }
</style>
