<script lang="ts">
  import DesignMessage from "../design/DesignMessage.svelte";
  import "./account-action-dialog.css";
  import Button from "../design/DesignButton.svelte";
  import { copyText } from "../services/clipboard";
  import { api } from "../services/api";

  let {scope, id, name, accountCount = 0, membership, t, busy, act, refresh}: {
    scope: "accounts" | "domains"; id: number; name: string; accountCount?: number; membership?: string;
    t: (key: string) => string; busy: boolean;
    act: (fn: () => Promise<void>) => Promise<void>; refresh: () => Promise<void>;
  } = $props();

  import Field from "../design/DesignTextField.svelte";

  let dialog = $state<HTMLDialogElement>();
  let confirmation = $state("");
  let copyNotice = $state("");
  const instruction = $derived(t("removalConfirmation").split("{name}"));
  const titleId = $props.id();

  let accountImpact = $state("");
  const actionLabel = $derived(t(scope === "accounts" ? "removeMailAccount" : "actionDelete"));

  function open() {
    confirmation = "";
    copyNotice = "";
    if (scope === "domains") {
      dialog?.showModal();
      return;
    }
    void act(async () => {
      const preview = await api<{messages: number; drafts: number; outstanding_deliveries: number}>(
        "accounts/" + id + "/deletion-preview"
      );
      accountImpact = t("accountRemovalImpact").replace("{messages}", String(preview.messages))
        .replace("{drafts}", String(preview.drafts)).replace("{jobs}", String(preview.outstanding_deliveries));
      dialog?.showModal();
    });
  }
  function confirmRemoval() {
    if (busy || confirmation !== name) return;
    dialog?.close();
    void act(async () => {
      const body = scope === "accounts" ? {address: confirmation} : {name: confirmation, membership};
      await api(scope + "/" + id, "DELETE", body);
      await refresh();
    });
  }
</script>

{#if scope === "accounts"}
  <Button variant="plain" size="small" iconOnCompact showDesktopIcon destructive icon="trash" label={t("removeMailAccount")} disabled={busy} onclick={open}>{t("actionDelete")}</Button>
{:else}
  <Button variant="danger" disabled={busy} onclick={open}>{t("actionDelete")}</Button>
{/if}
  <dialog class="account-action-dialog" bind:this={dialog} aria-labelledby={titleId}>
    <form onsubmit={event=>{event.preventDefault();confirmRemoval();}}>
      <header><h2 id={titleId}>{actionLabel}</h2>
        {#if scope === "domains"}
          <Button size="small" variant="plain" onclick={()=>dialog?.close()}>{t("closeMenu")}</Button>
        {/if}
      </header>
      <div class="content">
        <strong>{name}</strong>
        <p>{scope === "accounts" ? accountImpact : t("domainRemovalImpact").replace("{count}",String(accountCount))}</p>
        <Field label={t(scope === "accounts" ? "adminAddress" : "domainName")} bind:value={confirmation}>
          {#snippet hint()}
            {instruction[0]}<span class="copy-name" class:copied={copyNotice === "dnsCopied"}>{name}<Button variant="plain" size="small" icon={copyNotice === "dnsCopied" ? "check" : "copy"} label={t(copyNotice === "dnsCopied" ? "dnsCopied" : "copyMail") + " · " + name} onclick={async()=>{copyNotice=await copyText(name)}}/></span>{instruction[1]}
          {/snippet}
        </Field>
        {#if copyNotice === "dnsCopyFailed"}<DesignMessage text={t(copyNotice)}/>{/if}
      </div>
      <footer>
        <Button size="small" variant="secondary" onclick={()=>dialog?.close()}>{t("cancelEdit")}</Button>
        <Button type="submit" size="small" variant="danger" disabled={busy || confirmation !== name}>{actionLabel}</Button>
      </footer>
    </form>
  </dialog>
<style>

  .copy-name {
    display: inline-flex;
    align-items: center;
    gap: var(--space-xs);
    max-width: 100%;
    box-sizing: border-box;
    overflow-wrap: anywhere;
    margin-inline: var(--space-xs);
    padding-inline-start: var(--space-sm);
    border-radius: var(--radius-md);
    background: var(--color-surface-raised);
    vertical-align: middle;
  }
  .copy-name.copied :global(button) { color: var(--color-success); }
</style>
