<script lang="ts">
  import DomainClaim from "../domains/DomainClaim.svelte";
  let claimSecret = $state("");
  /** 다른 사용자가 같은 이름을 등록해 두고 아직 확인하지 않았을 때만 TXT로 가져오게 한다. */
  let claimNeeded = $state(false);
  let claimDomain = $state("");
  import DesignMessage from "../design/DesignMessage.svelte";
  import "../design/wizard-dialog.css";
  import { onMount } from "svelte";
  import { api, ApiError } from "../services/api";
  import type { Domain } from "../services/domain-directory";
  import Button from "../design/DesignButton.svelte";
  import DomainNameField from "./DomainNameField.svelte";
  import ConnectSteps from "./ConnectSteps.svelte";
  import CrayonMark from "../design/Widgets/CrayonMark.svelte";
  import StepTrail from "../design/Widgets/StepTrail.svelte";
  import Field from "../design/DesignTextField.svelte";
  import Password from "../design/DesignPasswordField.svelte";

  import PasswordRule from "../design/Widgets/PasswordRule.svelte";

  const minPasswordLength = 12;
  let { t, close, serverAdmin, initialLogin, login, ownedDomains = [] }: {
    serverAdmin: boolean;
    login: string;
    ownedDomains?: Domain[];
    initialLogin?: string;
    t: (key: string) => string;
    /** 창을 닫는다. 받기 연결을 마치고 닫으면 openMailbox가 true다. */
    /** next: 받기가 확인된 뒤 고른 다음 화면(받은 메일 전달 설정, 또는 웹메일). */
    close: (domain?: Domain, next?: "forward" | "mailbox") => void;
  } = $props();
  let dialog: HTMLDialogElement;
  let step = $state(0), busy = $state(false), error = $state("");
  let name = $state(""), description = $state("");
  let local = $state(""), password = $state("");
  /** 등록을 마친 도메인. 있으면 마지막 단계(메일 받기 연결)를 보여 준다. */
  let created = $state<Domain | null>(null), received = $state(false);
  const canonical = $derived(name.trim().toLowerCase().replace(/\.$/, ""));
  const matchingLogin = $derived(!!initialLogin && initialLogin.split("@")[1] === canonical);
  const titles = $derived(matchingLogin ? ["domainStep", "connectStepTitle"] : ["domainStep", "accountStep", "connectStepTitle"]);
  const connectStep = $derived(titles.length - 1);
  const incomplete = $derived(step === 0 ? !canonical : step === connectStep ? false : !local.trim() || [...password].length < minPasswordLength);

  onMount(() => {
    if (initialLogin) name = initialLogin.split("@")[1] ?? "";
    dialog.showModal();
  });

  function claimKey() {
    return JSON.stringify(["crayon-domain-claim", login, canonical]);
  }
  function loadClaim() {
    if (claimDomain === canonical && claimSecret) return;
    claimDomain = canonical;
    try { claimSecret = sessionStorage.getItem(claimKey()) ?? ""; }
    catch { claimSecret = ""; }
  }
  function deferClaim() {
    if (claimSecret && canonical === claimDomain) {
      try { sessionStorage.setItem(claimKey(), claimSecret); } catch { /* Storage may be disabled. */ }
    }
    close(undefined, "mailbox");
  }

  async function advance() {
    if (busy || incomplete) return;
    error = "";
    if (created) { close(created, received ? "forward" : undefined); return; }
    const existing = ownedDomains.find(domain => domain.name === canonical);
    if (existing) {
      created = existing;
      step = connectStep;
      return;
    }
    if (step < connectStep - 1) {
      step++;
      return;
    }
    loadClaim();
    busy = true;
    try {
      const { id } = await api<{id: number}>("domains", "POST", {
        name: canonical, claim_secret: claimSecret || undefined, description: description.trim(),
        dns: { hostname: "mail.crayon.email" },
        account: matchingLogin ? undefined : { local: local.trim(), password },
      });
      created = { id, name: canonical, active: true };
      try { sessionStorage.removeItem(claimKey()); } catch { /* Storage may be disabled. */ }
      step = connectStep;
    } catch (e) {
      error = e instanceof ApiError ? e.code : "network";
      if (error === "domainClaimTaken" || error === "domainClaimRequired") {
        // 처음에는 사정을 알리고, TXT를 넣은 뒤에도 안 되면 아직 반영되지 않았다고 알린다.
        if (claimNeeded) error = "domainClaimRequired";
        claimNeeded = true;
        step = 0;
      }
    } finally {
      busy = false;
    }
  }
</script>

<dialog class="wizard-dialog page" bind:this={dialog} aria-labelledby="wizard-heading"
  oncancel={event => { event.preventDefault(); if (!busy) close(created ?? undefined); }}>
  <header>
    <CrayonMark name="" />
    <StepTrail steps={titles.map(title => t(title))} current={step} label={t("domainStep")}/>
    <Button size="small" variant="plain" icon="close" label={t("closeMenu")} disabled={busy} onclick={() => close(created ?? undefined)}/>
  </header>
  <div class="wizard dialog-body">
    <h2 id="wizard-heading">{t(titles[step])}</h2>
    <form onsubmit={event => { event.preventDefault(); void advance(); }}>
      {#if created}
        <p role="status">{t("domainRegisteredForConnection").replace("{domain}", created.name)}</p>
        <ConnectSteps name={created.name} domain={created.id} {t} bind:received/>
      {:else if step === 0}
        <DomainNameField label={t("domainName")} bind:value={name}/>
        {#if !serverAdmin && claimNeeded}<DomainClaim domain={canonical} {t} bind:secret={claimSecret}/>{/if}
        <Field label={t("domainDescription")} bind:value={description} required={false}/>
      {:else}
        <Field label={t("localPart")} bind:value={local} disabled={busy} suffixText={"@" + canonical}/>
        <Password label={t("password")} show={t("showPassword")} hide={t("hidePassword")}
          bind:value={password} autocomplete="new-password" disabled={busy}>
          {#snippet hint()}<PasswordRule value={password} min={minPasswordLength} text={t("passwordHint")}/>{/snippet}
        </Password>
      {/if}
    </form>
    {#if error === "domainClaimTaken" || error === "domainClaimRequired"}
      <p role="status">{t(error)}</p>
    {:else if error}<DesignMessage error text={t(error)}/>{/if}
  </div>
  <footer>
    {#if created}
      {#if received}<Button variant="secondary" onclick={() => close(created!, "mailbox")}>{t("connectOpenMailbox")}</Button>{/if}
      <Button variant={received ? "primary" : "secondary"} onclick={advance}>{t(received ? "connectSetForward" : "connectLater")}</Button>
    {:else}
      {#if claimNeeded}<Button variant="secondary" disabled={busy} onclick={deferClaim}>{t("connectLater")}</Button>{/if}
      <Button variant="secondary" disabled={busy || step === 0} onclick={() => { step--; error = ""; }}>{t("back")}</Button>
      <Button disabled={busy || incomplete} onclick={advance}>{t(step === connectStep - 1 ? "connectRegister" : "queueNextShort")}</Button>
    {/if}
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
