<script lang="ts">
  import { api } from "../services/api";
  import type { Destination } from "./ClientSettings.svelte";
  import Field from "../design/DesignTextField.svelte";
  import Button from "../design/DesignButton.svelte";
  let { destination = $bindable(), account, busy, act, t }: {
    destination: Destination;
    account?: number;
    busy: boolean;
    act: (fn: () => Promise<void>) => Promise<void>;
    t: (key: string) => string;
  } = $props();
  let address = $state(""), code = $state("");
  function route(suffix = "") {
    return "mail/forward-destination" + suffix + (account === undefined ? "" : "?account=" + account);
  }
  async function requestCode() {
    await api(route(), "POST", {address: address.trim()});
    address = ""; code = "";
    destination = await api<Destination>(route());
  }
  async function toggleForwarding() {
    if (destination.enabled) await api(route("/active"), "DELETE");
    else await api(route("/active"), "POST", {address: destination.verified});
    destination = await api<Destination>(route());
  }
  async function clearDestination(pendingOnly = false) {
    if (pendingOnly) await api(route("/pending"), "DELETE", {address: destination.pending});
    else await api(route(), "DELETE");
    code = "";
    destination = await api<Destination>(route());
  }
  async function confirmCode() {
    await api(route("/confirm"), "POST", {code: code.trim()});
    code = "";
    destination = await api<Destination>(route());
  }
</script>
<div class="stack">
  {#if destination.domain_verification_required}<p>{t("forwarding_domain_unverified")}</p>{/if}
  {#if destination.verified}<p>{t("dns_verified")} · {destination.verified}</p>
    <Button variant="secondary" disabled={busy || destination.domain_verification_required} onclick={()=>act(toggleForwarding)}>{t(destination.enabled ? "forwardDisable" : "forwardEnable")}</Button>
  {/if}
  <form onsubmit={(e)=>{e.preventDefault();void act(requestCode);}}>
    <Field type="email" label={t("forwardAddress")} bind:value={address} disabled={busy} />
    <Button type="submit" disabled={busy || destination.domain_verification_required || !address.trim()}>{t("forwardSendCode")}</Button>
  </form>
  {#if destination.pending}
    <p>{t("forwardPending")} · {destination.pending}</p>
    <form onsubmit={(e)=>{e.preventDefault();void act(confirmCode);}}>
      <Field label={t("forwardCode")} bind:value={code} disabled={busy}/>
      <Button type="submit" disabled={busy || destination.domain_verification_required || !code.trim()}>{t("forwardConfirm")}</Button>
    </form>
    <Button variant="secondary" disabled={busy} onclick={()=>act(()=>clearDestination(true))}>{t("forwardCancelRequest")}</Button>
  {/if}
  {#if destination.verified}
    <Button variant="secondary" disabled={busy} onclick={()=>act(clearDestination)}>{t("forwardClear")}</Button>
  {/if}
</div>
