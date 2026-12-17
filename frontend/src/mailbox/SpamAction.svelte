<script lang="ts">
  import Button from "../design/DesignButton.svelte";
  import Dialog from "../design/DesignDialog.svelte";
  import DesignMessage from "../design/DesignMessage.svelte";
  import {api, ApiError} from "../services/api";
  let {t, path, sender, subject, disabled, changed}: {
    t: (key: string) => string; path: string; sender?: string | null; subject?: string | null;
    disabled: boolean; changed: () => Promise<void>;
  } = $props();
  let dialog: Dialog;
  let field = $state<"sender" | "subject" | "">("");
  let saving = $state(false), error = $state("");
  function open() {
    field = sender ? "sender" : subject ? "subject" : "";
    error = "";
    dialog.open();
  }
  async function save() {
    if (saving) return;
    error = "";
    saving = true;
    try {
      await api(path + "/classification", "POST", {spam: true, rule: field || undefined});
      dialog.close();
      await changed();
    } catch (e) { error = e instanceof ApiError ? e.code : "network"; }
    finally { saving = false; }
  }
</script>
<Button size="small" variant="plain" icon="security" iconOnCompact showDesktopIcon label={t("folderSpam")} {disabled} onclick={open}>{t("folderSpam")}</Button>
<Dialog bind:this={dialog} compact headingIcon="security" label={t("folderSpam")} doneLabel={t("closeMenu")}>
  <form class="stack" onsubmit={(event) => { event.preventDefault(); void save(); }}>
    <fieldset disabled={saving}>
      <legend>{t("spamRulePrompt")}</legend>
      {#if sender}<label><input type="radio" bind:group={field} value="sender"/> {t("queueSender")} · {sender}</label>{/if}
      {#if subject}<label><input type="radio" bind:group={field} value="subject"/> {t("subjectMail")} · {subject}</label>{/if}
      <label><input type="radio" bind:group={field} value=""/> {t("spamOnlyThis")}</label>
    </fieldset>
    {#if error}<DesignMessage error text={t(error)}/>{/if}
    <div class="actions"><Button type="submit" variant="primary" disabled={saving}>{t("saveShort")}</Button></div>
  </form>
</Dialog>
<style>
  fieldset { display: grid; gap: var(--space-sm); min-inline-size: 0; padding: 0; border: 0; }
  legend { margin-block-end: var(--space-md); }
  label { overflow-wrap: anywhere; cursor: pointer; }
  .actions { display: flex; justify-content: flex-end; }
</style>
