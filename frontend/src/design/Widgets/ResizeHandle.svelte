<script lang="ts">
  let { label, value, min, max, step, unitsPerPixel = 1, edge = false, change }: {
    label: string; value: number; min: number; max: number; step: number;
    unitsPerPixel?: number; edge?: boolean; change: (value: number) => void;
  } = $props();
  let handle: HTMLDivElement;
  let startX = 0, startValue = 0;
  function resize(next: number) { change(Math.min(max, Math.max(min, next))); }
  function start(event: PointerEvent) {
    if (!event.isPrimary || event.button !== 0) return;
    startX = event.clientX;
    startValue = value;
    handle.setPointerCapture(event.pointerId);
  }
  function move(event: PointerEvent) {
    if (handle.hasPointerCapture(event.pointerId)) resize(startValue + (event.clientX - startX) * unitsPerPixel);
  }
  function keydown(event: KeyboardEvent) {
    switch (event.key) {
      case "ArrowLeft": resize(value - step); break;
      case "ArrowRight": resize(value + step); break;
      case "Home": resize(min); break;
      case "End": resize(max); break;
      default: return;
    }
    event.preventDefault();
  }
</script>

<!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions (Keyboard-adjustable separator.) -->
<div class="separator" class:edge role="separator" tabindex="0" aria-orientation="vertical"
  aria-label={label} aria-valuemin={min} aria-valuemax={max} aria-valuenow={Math.round(value)}
  bind:this={handle} onpointerdown={start} onpointermove={move} onkeydown={keydown}></div>

<style>
  .separator {
    position: relative;
    z-index: 1;
    justify-self: center;
    width: var(--size-hit-pointer);
    cursor: col-resize;
    touch-action: none;
    user-select: none;
  }
  .separator::after {
    content: "";
    position: absolute;
    inset-block: 0;
    left: 50%;
    width: var(--size-border);
    background: var(--color-divider);
  }
  .separator:hover::after, .separator:focus-visible::after { background: var(--color-focus); }
  .edge { position: absolute; inset-block: 0; inset-inline-end: 0; width: var(--space-sm); }
  .edge::after { left: auto; inset-inline-end: 0; }
</style>
