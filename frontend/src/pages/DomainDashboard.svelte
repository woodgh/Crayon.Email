<script lang="ts">
  import Button from "../design/DesignButton.svelte";

  let { t, busy, add }: {
    t: (key: string) => string;
    busy: boolean;
    add?: () => void;
  } = $props();
</script>

<div class="empty">
  <p>{t(add ? "emptyOwnDomains" : "emptyDomains")}</p>
  {#if add}<div><Button icon="plus" disabled={busy} onclick={add}>{t("addDomain")}</Button></div>{/if}
</div>

<style>
  .empty {
    display: grid;
    justify-items: center;
    gap: var(--space-md);
    padding-block: var(--space-xxxl);
    text-align: center;
  }
  .empty p {
    margin: 0;
  }
</style>
