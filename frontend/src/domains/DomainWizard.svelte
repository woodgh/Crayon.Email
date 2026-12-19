<script lang="ts">
  import DesignMessage from "../design/DesignMessage.svelte";
  import "../design/wizard-dialog.css";
  import { onMount } from "svelte";
  import { api, ApiError } from "../services/api";
  import type { Domain } from "../services/domain-directory";
  import Button from "../design/DesignButton.svelte";
  import { normalizeDomain, validDomainName } from "./domainName";
  import DomainNameField from "./DomainNameField.svelte";
  import CrayonMark from "../design/Widgets/CrayonMark.svelte";
  import StepTrail from "../design/Widgets/StepTrail.svelte";
  import Field from "../design/DesignTextField.svelte";
  import Password from "../design/DesignPasswordField.svelte";

  import PasswordRule from "../design/Widgets/PasswordRule.svelte";

  const minPasswordLength = 12;
  let { t, close, initialLogin, ownedDomains = [] }: {
    ownedDomains?: Domain[];
    initialLogin?: string;
    t: (key: string) => string;
    close: (domain?: Domain, next?: "pending") => void;
  } = $props();
  let dialog: HTMLDialogElement;
  let step = $state(0), busy = $state(false), error = $state("");
  let name = $state(""), description = $state("");
  let local = $state(""), password = $state("");
  const canonical = $derived(normalizeDomain(name));
  const matchingLogin = $derived(!!initialLogin && initialLogin.split("@")[1] === canonical);
  const titles = $derived(matchingLogin ? ["domainStep"] : ["domainStep", "accountStep"]);
  const lastStep = $derived(titles.length - 1);
  const incomplete = $derived(step === 0 ? !validDomainName(name) : !local.trim() || [...password].length < minPasswordLength);

  onMount(() => {
    dialog.showModal();
  });

  async function advance() {
    if (busy || incomplete) return;
    error = "";
    const existing = ownedDomains.find(domain => domain.name === canonical);
    if (existing) {
      close(existing);
      return;
    }
    if (step < lastStep) {
      step++;
      return;
    }
    busy = true;
    try {
      const { id } = await api<{id: number | null}>("domains", "POST", {
        name: canonical, defer_claim: true, description: description.trim(),
        dns: { hostname: "mail.crayon.email" },
        account: matchingLogin ? undefined : { local: local.trim(), password },
      });
      if (id === null) close(undefined, "pending");
      else close({ id, name: canonical, active: true });
    } catch (e) {
      error = e instanceof ApiError ? e.code : "network";
    } finally {
      busy = false;
    }
  }
</script>

<dialog class="wizard-dialog page" bind:this={dialog} aria-labelledby="wizard-heading"
  oncancel={event => { event.preventDefault(); if (!busy) close(); }}>
  <header>
    <CrayonMark name="" />
    <StepTrail steps={titles.map(title => t(title))} current={step} label={t("domainStep")}/>
    <Button size="small" variant="plain" icon="close" label={t("closeMenu")} disabled={busy} onclick={() => close()}/>
  </header>
  <div class="wizard dialog-body">
    <h2 id="wizard-heading">{t(titles[step])}</h2>
    <form onsubmit={event => { event.preventDefault(); void advance(); }}>
      {#if step === 0}
        <DomainNameField hint={t("domainFormatRule")} label={t("domainName")} disabled={busy} bind:value={name}/>
        <Field label={t("domainDescription")} bind:value={description} required={false}/>
      {:else}
        <Field label={t("localPart")} bind:value={local} disabled={busy} suffixText={"@" + canonical}/>
        <Password label={t("password")} show={t("showPassword")} hide={t("hidePassword")}
          bind:value={password} autocomplete="new-password" disabled={busy}>
          {#snippet hint()}<PasswordRule value={password} min={minPasswordLength} text={t("passwordHint")}/>{/snippet}
        </Password>
      {/if}
    </form>
    {#if error}<DesignMessage error text={t(error)}/>{/if}
  </div>
  <footer>
      <Button variant="secondary" disabled={busy || step === 0} onclick={() => { step--; error = ""; }}>{t("back")}</Button>
      <Button disabled={busy || incomplete} onclick={advance}>{t(step === lastStep ? "domainStep" : "queueNextShort")}</Button>
  </footer>
</dialog>
<style>
  .wizard-dialog > .dialog-body { min-height: 0; }
  h2 { margin: 0; font-size: calc(var(--text-display-size) * 1.25); line-height: 1.2; }
  /* 도메인 등록은 화면 전체를 쓰는 단계 페이지다: 종이 바탕, 위에 로고와 단계, 가운데 한 줄 너비의 내용. */
  .wizard-dialog.page {
    width: 100%;
    height: 100%;
    max-width: none;
    max-height: none;
    margin: 0;
    border: 0;
    border-radius: 0;
    box-shadow: none;
    background: var(--page-fill);
  }
  .page > header,
  .page > footer {
    background: transparent;
    padding-inline: max(var(--space-lg), calc((100% - var(--breakpoint-regular)) / 2));
  }
  .page > header {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr) auto;
    align-items: center;
    gap: var(--space-lg);
    min-height: calc(var(--app-header-height) + env(safe-area-inset-top, 0px));
    padding: env(safe-area-inset-top, 0px) var(--space-md) 0;
    border-bottom: var(--size-border) solid var(--color-divider);
  }
  .page > footer {
    padding-block: var(--space-lg);
    border-top: var(--size-rim) dashed var(--color-border);
  }
  .page > .dialog-body {
    flex: 1;
    width: min(100%, var(--breakpoint-regular));
    margin-inline: auto;
  }
</style>
