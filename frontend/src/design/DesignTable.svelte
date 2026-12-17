<script lang="ts">
  import type { Snippet } from "svelte";
  let { children, fitRows = false }: { children: Snippet; fitRows?: boolean } = $props();
</script>

<div class="design-table" class:fitRows>{@render children()}</div>

<style>
  .design-table {
    container: design-table / inline-size;
    min-width: 0;
    overflow-x: auto;
    border: var(--size-border) solid var(--color-border-strong);
    border-radius: var(--radius-md);
    background: var(--color-surface-raised);
    color: var(--color-text);
  }
  .design-table.fitRows {
    block-size: auto;
    min-block-size: max-content;
    max-block-size: none;
    overflow-y: hidden;
  }
  .design-table > :global(table) {
    width: 100%;
    border-collapse: collapse;
    white-space: nowrap;
    font-variant-numeric: tabular-nums;
  }
  .design-table :global(th), .design-table :global(td) { text-align: start; }
  .design-table :global(thead th) {
    background: var(--color-selected);
    color: var(--color-text);
    font-weight: var(--text-body-bold-weight);
    border-bottom: var(--size-border) solid var(--color-border-strong);
  }
  .design-table :global(tbody tr + tr) { border-top: var(--size-border) solid var(--color-border-strong); }
</style>
