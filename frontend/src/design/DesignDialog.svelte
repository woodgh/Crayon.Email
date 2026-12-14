<script lang="ts">
  import "./wizard-dialog.css";
  import type { Snippet } from "svelte";
  import HeadingLabel from "./Widgets/HeadingLabel.svelte";
  import type { IconName } from "./DesignIcon.svelte";
  import Button from "./DesignButton.svelte";

  let { label, doneLabel, children, headingIcon, compact = false }: { headingIcon?: IconName; compact?: boolean; label: string; doneLabel: string; children: Snippet } = $props();
  let dialog: HTMLDialogElement;
  let visible = $state(false);

  export function close() { dialog.close(); }

  export function open() {
    dialog.showModal();
    visible = true;
  }
</script>

<dialog class="wizard-dialog" class:compact class:compact-width={compact} bind:this={dialog} aria-label={label} onclose={() => visible = false}>
  {#if compact}<header><h2>{#if headingIcon}<HeadingLabel icon={headingIcon} text={label}/>{:else}{label}{/if}</h2><Button variant="plain" size="small" icon="close" label={doneLabel} onclick={() => dialog.close()}/></header>{/if}
  {#if visible}<div class="dialog-body">{@render children()}</div>{/if}
  {#if !compact}<footer><Button size="small" onclick={() => dialog.close()}>{doneLabel}</Button></footer>{/if}
</dialog>

<style>
  .compact > header { border: 0; background: transparent; padding-block: var(--space-md) 0; }
  .compact h2 { margin: 0; font-size: var(--text-title-size); }
  .compact > .dialog-body { min-height: 0; padding-top: var(--space-sm); }
</style>
