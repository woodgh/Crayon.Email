<script lang="ts">
  import Dialog from "./DesignDialog.svelte";
  import { messages } from "./messages";
  let { t }: { t: (key: string) => string } = $props();
  let dialog: Dialog;
  $effect(() => { if ($messages[0]) dialog.open(); });
</script>

<Dialog bind:this={dialog} compact label={t($messages[0]?.error ? "messageError" : "messageInfo")}
  headingIcon={$messages[0]?.error ? "warning" : "list"} doneLabel={t("closeMenu")}
  ondismiss={() => messages.update(queue => queue.slice(1))}>
  <p>{$messages[0]?.text}</p>
</Dialog>

<style>
  p { margin: 0; white-space: pre-line; overflow-wrap: anywhere; }
</style>
