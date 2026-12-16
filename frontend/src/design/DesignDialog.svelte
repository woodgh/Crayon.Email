<script lang="ts">
  import "./wizard-dialog.css";
  import type { Snippet } from "svelte";
  import HeadingLabel from "./Widgets/HeadingLabel.svelte";
  import type { IconName } from "./DesignIcon.svelte";
  import Button from "./DesignButton.svelte";

  let { ondismiss, label, doneLabel, children, headingIcon, compact = false, wide = false, large = false }: { ondismiss?: () => void; headingIcon?: IconName; compact?: boolean; wide?: boolean; /** 넓은 화면을 거의 채우는 큰 창(설정 등). wide와 함께 쓴다. */ large?: boolean; label: string; doneLabel: string; children: Snippet } = $props();
  let dialog: HTMLDialogElement;
  let visible = $state(false);

  export function close() { dialog.close(); }

  export function open() {
    if (!dialog.open) dialog.showModal();
    visible = true;
  }
</script>

<dialog class="wizard-dialog" class:compact class:wide class:large class:compact-width={compact && !wide} bind:this={dialog} aria-label={label} onclose={() => { visible = false; ondismiss?.(); }}>
  {#if compact}<header><h2>{#if headingIcon}<HeadingLabel icon={headingIcon} text={label}/>{:else}{label}{/if}</h2><Button variant="plain" size="small" icon="close" label={doneLabel} onclick={() => dialog.close()}/></header>{/if}
  {#if visible}<div class="dialog-body">{@render children()}</div>{/if}
  {#if !compact}<footer><Button size="small" onclick={() => dialog.close()}>{doneLabel}</Button></footer>{/if}
</dialog>

<style>
  .wide { height: min(36rem, calc(100dvh - var(--space-xl))); }
  .large { width: min(calc(100% - var(--space-xl)), var(--dialog-max-width, var(--breakpoint-wide))); height: min(52rem, calc(100dvh - var(--space-xl))); }
  .wide > .dialog-body { flex: 1; align-content: stretch; grid-template-rows: minmax(0, 1fr); }
  @media (max-width: 600px) {
    .wide { height: min(42rem, calc(100dvh - var(--space-lg))); }
    .wide > .dialog-body { padding-inline: var(--space-md); }
  }
  .compact > header { border: 0; background: transparent; padding-block: var(--space-md) 0; }
  .compact h2 { margin: 0; font-size: var(--text-title-size); }
  .compact > .dialog-body { min-height: 0; padding-top: var(--space-sm); }
</style>
