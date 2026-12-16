<script lang="ts">
  import DesignMessage from "../design/DesignMessage.svelte";
  import "../design/wizard-dialog.css";
  import { onMount } from "svelte";
  import { api, ApiError } from "../services/api";
  import type { Domain } from "../services/domain-directory";
  import Button from "../design/DesignButton.svelte";
  import DnsAuthority from "./DnsAuthority.svelte";
  import DomainNameField from "./DomainNameField.svelte";
  import Field from "../design/DesignTextField.svelte";
  import Password from "../design/DesignPasswordField.svelte";

  let { t, close, initialLogin }: {
    initialLogin?: string;
    t: (key: string) => string;
    close: (domain?: Domain) => void;
  } = $props();
  let dialog: HTMLDialogElement;
  let step = $state(0), busy = $state(false), error = $state("");
  let name = $state(""), description = $state("");
  let local = $state(""), password = $state("");
  const canonical = $derived(name.trim().toLowerCase().replace(/\.$/, ""));
  const matchingLogin = $derived(!!initialLogin && initialLogin.split("@")[1] === canonical);
  const titles = $derived(matchingLogin ? ["domainStep"] : ["domainStep", "accountStep"]);
  const incomplete = $derived(step === 0 ? !canonical : !local.trim() || !password);

  onMount(() => {
    if (initialLogin) name = initialLogin.split("@")[1] ?? "";
    dialog.showModal();
  });

  async function advance() {
    if (busy || incomplete) return;
    error = "";
    if (step < titles.length - 1) {
      step++;
      return;
    }
    busy = true;
    try {
      const { id } = await api<{id: number}>("domains", "POST", {
        name: canonical, description: description.trim(),
        dns: { hostname: "mail.crayon.email" },
        account: matchingLogin ? undefined : { local: local.trim(), password },
      });
      close({ id, name: canonical, active: true });
    } catch (e) {
      error = e instanceof ApiError ? e.code : "network";
    } finally {
      busy = false;
    }
  }
</script>

<dialog class="wizard-dialog" bind:this={dialog} aria-labelledby="wizard-heading"
  oncancel={event => { event.preventDefault(); if (!busy) close(); }}>
  <header>
    <small>{step + 1} / {titles.length}</small>
    <Button size="small" variant="plain" icon="close" label={t("closeMenu")} disabled={busy} onclick={() => close()}/>
  </header>
  <div class="wizard dialog-body">
    <h2 id="wizard-heading">{t(titles[step])}</h2>
    <form onsubmit={event => { event.preventDefault(); void advance(); }}>
      {#if step === 0}
        <DomainNameField label={t("domainName")} bind:value={name}/>
        <DnsAuthority name={canonical} {t}/>
        <Field label={t("domainDescription")} bind:value={description} required={false}/>
      {:else}
        <Field label={t("localPart")} bind:value={local} disabled={busy} suffixText={"@" + canonical}/>
        <Password label={t("password")} show={t("showPassword")} hide={t("hidePassword")}
          bind:value={password} autocomplete="new-password" disabled={busy}/>
      {/if}
    </form>
    {#if error}<DesignMessage error text={t(error)}/>{/if}
  </div>
  <footer>
    <Button size="small" variant="secondary" disabled={busy || step === 0} onclick={() => { step--; error = ""; }}>{t("back")}</Button>
    <Button size="small" disabled={busy || incomplete} onclick={advance}>{t(step === titles.length - 1 ? "wizardFinish" : "queueNextShort")}</Button>
  </footer>
</dialog>
<style>
  .wizard-dialog > .dialog-body { min-height: 0; }
  h2 { margin: 0; }
</style>
