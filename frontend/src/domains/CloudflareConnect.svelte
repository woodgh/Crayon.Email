<script lang="ts">
  import { onMount } from "svelte";
  import Button from "../design/DesignButton.svelte";
  import Dialog from "../design/DesignDialog.svelte";
  import ConnectSteps from "./ConnectSteps.svelte";
  let { name, domain, t, startDns }: { name:string; startDns: () => boolean; domain: number; t: (key: string) => string } = $props();
  let dialog: Dialog;
  let open = $state(false);
  function begin() { open = true; dialog.open(); }
  onMount(() => { if (startDns()) begin(); });
</script>

<Button variant="secondary" icon="dns" onclick={begin}>{t("connectDomain")}</Button>
<Dialog bind:this={dialog} compact label={t("connectDomain")} doneLabel={t("closeMenu")} ondismiss={() => { open = false; }}>
  {#if open}<ConnectSteps {name} {domain} {t}/>{/if}
</Dialog>
