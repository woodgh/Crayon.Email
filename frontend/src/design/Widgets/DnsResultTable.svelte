<script lang="ts">
  import "../dns-table.css";
  import type { Snippet } from "svelte";
  let {label, headers, rows = [], body}: {label: string; headers: string[]; rows?: (string | number)[][]; body?: Snippet} = $props();
</script>

<div class="dns-table">
  <table aria-label={label}>
    <thead><tr>{#each headers as heading}<th scope="col">{heading}</th>{/each}</tr></thead>
    <tbody>{#if body}{@render body()}{:else}{#each rows as row}<tr>{#each row as value}<td>{value}</td>{/each}</tr>{/each}{/if}</tbody>
  </table>
</div>

<style>
  th, tbody :global(td) { padding: var(--space-sm) var(--space-md); }
  th { font-size: var(--text-caption-size); }
  tbody :global(td) { font-family: var(--font-family-mono); }
</style>
