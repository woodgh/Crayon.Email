<script lang="ts">
  import Field from "../design/DesignTextField.svelte";
  import DomainFavicon from "./DomainFavicon.svelte";

  let { value = $bindable(""), label, disabled = false }: { value?: string; label: string; disabled?: boolean } = $props();
</script>

<Field {label} {disabled} bind:value>
  {#snippet prefix()}<span class="preview"><DomainFavicon name={value}/></span>{/snippet}
</Field>

<style>
  .preview {
    --size-icon: calc(var(--input-small-height) / 2);
    margin-inline-end: calc(var(--space-sm) - var(--space-xs));
    display: grid;
    grid-template: minmax(0, 1fr) / minmax(0, 1fr);
    place-items: center;
    overflow: hidden;
    flex: none;
    width: var(--size-icon);
    height: var(--size-icon);
    border-radius: var(--radius-sm);
    color: var(--color-brand-accent);
  }
</style>
