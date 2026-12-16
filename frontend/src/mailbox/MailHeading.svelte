<script lang="ts">
  import type { Snippet } from "svelte";
  import HeadingLabel from "../design/Widgets/HeadingLabel.svelte";
  import Dropdown from "../design/DesignDropdownButton.svelte";
  import type { IconName } from "../design/DesignIcon.svelte";
  let { title, icon, children, navigation }: {
    title: string;
    icon: IconName;
    children?: Snippet;
    navigation?: {
      selected: string;
      options: {value: string; name: string; icon: IconName}[];
      disabled: boolean;
      change: (value: string) => void;
    };
  } = $props();
</script>

<div class="mail-heading">
  <div class="heading-control">
    <h2 class:switchable={!!navigation?.options.length}><HeadingLabel {icon} text={title}/></h2>
    {#if navigation?.options.length}
      <div class="folder-picker">
        <Dropdown variant="quiet" menuAlign="start" label={title} {...navigation}>
          {#snippet triggerContent()}<span class="folder-title"><HeadingLabel {icon} text={title}/></span>{/snippet}
        </Dropdown>
      </div>
    {/if}
  </div>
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
  .heading-control { min-width: 0; }
  .folder-picker { display: none; }
  @media (max-width: 600px) {
    h2.switchable { display: none; }
    .folder-picker { display: block; }
    .folder-picker :global(.DesignDropdownButton > button) { padding-inline: var(--space-lg); border: 0; font: inherit; color: inherit; }
    .folder-title { min-width: 0; font-size: var(--text-title-size); font-weight: bold; --size-icon: var(--text-headline-size); }
  }
  h2 {
    --size-icon: var(--text-headline-size);
    margin: 0;
    min-width: 0;
  }
</style>
