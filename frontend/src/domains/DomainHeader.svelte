<script lang="ts">
  import DesignMessage from "../design/DesignMessage.svelte";
  import type { Snippet } from "svelte";
  import Button from "../design/DesignButton.svelte";
  import ButtonGroup from "../design/DesignButtonGroup.svelte";
  import DesignDialog from "../design/DesignDialog.svelte";
  import { api } from "../services/api";
  import { copyText } from "../services/clipboard";
  import DomainFavicon from "./DomainFavicon.svelte";
  import type { Domain } from "../services/domain-directory";
  let { domain, description, t, disabled = false, act, createAccount, action }: {
    domain: Domain;
    description?: string;
    t: (key: string) => string;
    disabled?: boolean;
    act: (fn: () => Promise<void>) => Promise<void>;
    action?: Snippet;
    createAccount?: () => void;
  } = $props();
  let inviteDialog: DesignDialog;
  let inviteLink = $state("");
  let copyNotice = $state("");
  const copied = $derived(copyNotice === "dnsCopied");
  async function invite() {
    const { token } = await api<{token: string}>("domains/" + domain.id + "/mailbox-invites", "POST");
    const url = new URL("/", location.origin);
    url.hash = new URLSearchParams({ invite: token }).toString();
    inviteLink = url.href;
    copyNotice = "";
    inviteDialog.open();
  }
</script>

<div class="DomainHeader">
  <div class="hero">
    {#if !createAccount}
      <span class="mark"><DomainFavicon name={domain.name} domainId={domain.id} large /></span>
      <div class="title">
        <strong>{domain.name}</strong>
        <span>{description ?? ""}</span>
      </div>
    {/if}
    {@render action?.()}
    {#if createAccount}
      <div class="account-actions">
        <ButtonGroup label={t("accounts")}>
          <Button icon="plus" variant="secondary" size="small" {disabled} onclick={createAccount}>{t("create")}</Button>
          <Button icon="link" variant="secondary" size="small" {disabled} onclick={() => act(invite)}>{t("invite")}</Button>
        </ButtonGroup>
      </div>
    {/if}
  </div>
</div>

<DesignDialog compact bind:this={inviteDialog} label={t("invite")} doneLabel={t("closeMenu")}>
  <p class="invite-help">{t("inviteHelp")}</p>
  <div class="invite-row">
    <span class="invite-link" dir="ltr">{inviteLink.split("#")[0]}#invite=…</span>
    <Button size="small" variant="secondary" icon={copied ? "check" : "copy"} onclick={async () => copyNotice = await copyText(inviteLink)}>
      <span aria-live="polite">{t(copied ? "copyDone" : "copyMail")}</span>
    </Button>
  </div>
  {#if copyNotice === "dnsCopyFailed"}<input readonly aria-label={t("invite")} value={inviteLink} onfocus={event => event.currentTarget.select()}/>{/if}
  {#if copyNotice === "dnsCopyFailed"}<DesignMessage text={t(copyNotice)}/>{/if}
</DesignDialog>

<style>
  .invite-help { margin: 0; }
  .invite-row {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    align-items: center;
    gap: var(--space-sm);
    border: var(--size-border) solid var(--color-divider);
    border-radius: var(--radius-md);
    background: var(--color-surface);
    padding: var(--space-xs) var(--space-xs) var(--space-xs) var(--space-md);
  }
  .invite-link { overflow: hidden; white-space: nowrap; text-overflow: ellipsis; font-family: var(--font-family-mono); }

  @media (max-width: 600px) {
    .hero { flex-wrap: wrap; }
  }
  .account-actions { margin-inline-start: auto; }
  .DomainHeader {
    display: grid;
    gap: var(--space-lg);
    min-width: 0;
    margin-bottom: var(--space-lg);
  }
  .hero {
    display: flex;
    align-items: center;
    gap: var(--space-lg);
    min-width: 0;
  }
  .mark {
    display: grid;
    flex: none;
    place-items: center;
    width: var(--space-xxxl);
    height: var(--space-xxxl);
    overflow: hidden;
    border-radius: var(--radius-lg);
    color: var(--color-brand-accent);
  }
  .title {
    flex: 1;
    display: grid;
    gap: var(--space-xs);
    min-width: 0;
  }
  .title span {
    min-block-size: var(--text-caption-line);
    overflow-wrap: anywhere;
    color: var(--color-text-secondary);
    font-size: var(--text-caption-size);
    line-height: var(--text-caption-line);
  }
</style>
