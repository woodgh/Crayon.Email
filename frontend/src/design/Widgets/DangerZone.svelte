<script lang="ts">
  import type { Snippet } from "svelte";
  import HeadingLabel from "./HeadingLabel.svelte";
  let { title, children }: { title: string; children: Snippet } = $props();
  const heading = $props.id();
</script>
<section class="danger-box" aria-labelledby={heading}>
  <h2 id={heading}><HeadingLabel icon="warning" text={title}/></h2>
  {@render children()}
</section>
<style>
  h2 { margin: 0; padding: var(--space-lg) var(--space-lg) 0; color: var(--color-danger); font-size: var(--text-title-size); }
  .danger-box {
    border: var(--size-border) solid var(--color-danger);
    border-radius: var(--radius-lg);
    background: var(--color-surface-raised);
  }
</style>
