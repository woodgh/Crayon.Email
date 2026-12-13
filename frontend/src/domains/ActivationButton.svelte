<script lang="ts">
  import "./account-action-dialog.css";
  import Button from "../design/DesignButton.svelte";
  import { api } from "../services/api";

  let { scope, id, name, active = $bindable(), busy, t, act, onDisabled }: {
    scope: "domains" | "accounts";
    id: number;
    name: string;
    active: boolean;
    busy: boolean;
    t: (key: string) => string;
    act: (fn: () => Promise<void>) => Promise<void>;
    onDisabled?: () => Promise<void>;
  } = $props();

  let dialog = $state<HTMLDialogElement>();
  const titleId = $props.id();

  function requestAccountChange() {
    if (active) dialog?.showModal();
    else void act(() => toggle(true));
  }

  async function toggle(enabled: boolean) {
    if (!enabled && scope === "domains") {
      const message = t("disableDomainPrompt");
      if (!window.confirm(message.replace("{name}", () => name))) return;
    }
    await api(scope + "/" + id, "PATCH", {active: enabled});
    active = enabled;
    if (!enabled) await onDisabled?.();
  }
</script>

{#if scope === "accounts"}
  <Button variant="plain" size="small" iconOnCompact showDesktopIcon icon={active ? "pause" : "play"} label={t(active ? "disableAccount" : "enableAccount")} disabled={busy} onclick={requestAccountChange}>{t(active ? "actionDisable" : "actionEnable")}</Button>
  <dialog class="account-action-dialog" bind:this={dialog} aria-labelledby={titleId}>
    <header><h2 id={titleId}>{t("disableAccount")}</h2></header>
    <div class="content"><p>{t("disableAccountPrompt").replace("{name}", () => name)}</p></div>
    <footer>
      <Button size="small" variant="secondary" onclick={() => dialog?.close()}>{t("cancelEdit")}</Button>
      <Button size="small" variant="danger" disabled={busy} onclick={() => { dialog?.close(); void act(() => toggle(false)); }}>{t("actionDisable")}</Button>
    </footer>
  </dialog>
{:else}
  <Button variant={active ? "danger" : "secondary"} disabled={busy} onclick={() => act(() => toggle(!active))}>{t(active ? "actionDisable" : "actionEnable")}</Button>
{/if}
