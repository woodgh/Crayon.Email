<script lang="ts">
  import type { Snippet } from "svelte";
  let { label, children, borderless = false }: { label: string; borderless?: boolean; children: Snippet } = $props();
</script>

<div class="button-group" class:borderless role="group" aria-label={label}>
  {@render children()}
</div>

<style>
  .button-group {
    display: inline-flex;
    align-items: stretch;
    border: var(--size-border) solid var(--color-divider);
    border-radius: var(--button-radius);
  }
  .button-group > :global(button.DesignButton[class]) {
    border: 0;
    box-shadow: none;
  }
  .button-group.borderless { border: 0; }
  .button-group:not(.borderless) > :global(button.DesignButton + button.DesignButton) {
    border-inline-start: var(--size-border) solid var(--color-divider);
  }
  .button-group > :global(button:not(:first-child)) {
    border-start-start-radius: 0;
    border-end-start-radius: 0;
  }
  .button-group > :global(button:not(:last-child)) {
    border-start-end-radius: 0;
    border-end-end-radius: 0;
  }
  .button-group > :global(button:focus-visible) { z-index: 1; }
</style>
