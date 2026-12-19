<script lang="ts">
  import type { Snippet } from "svelte";
  import HeadingLabel from "../design/Widgets/HeadingLabel.svelte";
  import type { IconName } from "../design/DesignIcon.svelte";
  let { title, icon, children }: {
    title: string;
    icon: IconName;
    children?: Snippet;
  } = $props();
</script>

<div class="mail-heading">
  <h2><HeadingLabel {icon} text={title}/></h2>
  {#if children}{@render children()}{/if}
</div>

<style>
  .mail-heading {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-sm);
    min-height: var(--control-height);
  }
  h2 {
    --size-icon: var(--text-headline-size);
    margin: 0;
    min-width: 0;
  }
</style>
