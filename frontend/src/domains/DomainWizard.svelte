<script lang="ts">
  import "../design/wizard-dialog.css";
  import { onMount } from "svelte";
  import { api, ApiError } from "../services/api";
  import type { ServiceDns } from "./setupGuide";
  import type { Domain } from "../services/domain-directory";
  import Button from "../design/DesignButton.svelte";
  import DomainNameField from "./DomainNameField.svelte";
  import Field from "../design/DesignTextField.svelte";
  import Password from "../design/DesignPasswordField.svelte";

  let { t, close }: {
    t: (key: string) => string;
    close: (domain?: Domain) => void;
  } = $props();
  let dialog: HTMLDialogElement;
  let step = $state(0), busy = $state(false), error = $state("");
  let name = $state(""), description = $state(""), customHost = $state<string | null>(null);
  let local = $state(""), password = $state("");
  let service = $state<ServiceDns | null>(null), loaded = $state(false);
  const canonical = $derived(name.trim().toLowerCase().replace(/\.$/, ""));
  const hostname = $derived(customHost ?? service?.mx ?? (canonical ? "mail." + canonical : ""));
  const titles = ["domainStep", "accountStep"];
  const incomplete = $derived(step === 0 ? !canonical || !hostname.trim() : !!local.trim() !== !!password);

  onMount(() => {
    dialog.showModal();
    api<ServiceDns | null>("system/service-dns").then(value => { service = value; loaded = true; })
      .catch(e => { error = e instanceof ApiError ? e.code : "network"; });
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
        dns: { hostname: hostname.trim() },
        account: local.trim() ? { local: local.trim(), password } : null,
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
        <Field label={t("domainDescription")} bind:value={description} required={false}/>
        <Field label={t("dnsHost")} bind:value={() => hostname, value => customHost = value}/>
      {:else}
        <Field label={t("localPart")} bind:value={local} disabled={busy} required={false} suffixText={"@" + canonical}/>
        <Password label={t("password")} show={t("showPassword")} hide={t("hidePassword")}
          bind:value={password} autocomplete="new-password" disabled={busy}/>
      {/if}
    </form>
    {#if error}<p role="alert">{t(error)}</p>{/if}
  </div>
  <footer>
    <Button size="small" variant="secondary" disabled={busy || step === 0} onclick={() => { step--; error = ""; }}>{t("back")}</Button>
    <Button size="small" disabled={busy || !loaded || incomplete} onclick={advance}>{t(step === titles.length - 1 ? "wizardFinish" : "queueNextShort")}</Button>
  </footer>
</dialog>
<style>
  .wizard-dialog > .dialog-body { min-height: 0; }
  h2, p { margin: 0; }
</style>
