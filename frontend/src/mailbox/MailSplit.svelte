<script lang="ts">
  import type { Snippet } from "svelte";

  let { selected, label, messageList, reader }: {
    selected: boolean;
    label: string;
    messageList: Snippet;
    reader: Snippet;
  } = $props();

  let layout: HTMLDivElement;
  let separator: HTMLDivElement;
  let width = $state<number>();
  let layoutWidth = $state(0);
  let offset = 0;
  const minimum = 20;
  const maximum = 70;

  function resize(percent: number) {
    width = Math.max(minimum, Math.min(maximum, percent));
  }

  function start(event: PointerEvent) {
    if (!event.isPrimary || event.button !== 0) return;
    offset = event.clientX - separator.getBoundingClientRect().left - separator.offsetWidth / 2;
    separator.setPointerCapture(event.pointerId);
  }

  function move(event: PointerEvent) {
    if (!separator.hasPointerCapture(event.pointerId) || !layoutWidth) return;
    resize((event.clientX - offset - layout.getBoundingClientRect().left) / layoutWidth * 100);
  }

  function keydown(event: KeyboardEvent) {
    const current = (separator.getBoundingClientRect().left + separator.offsetWidth / 2
      - layout.getBoundingClientRect().left) / layoutWidth * 100;
    switch (event.key) {
      case "ArrowLeft": resize(current - 2); break;
      case "ArrowRight": resize(current + 2); break;
      case "Home": resize(minimum); break;
      case "End": resize(maximum); break;
      default: return;
    }
    event.preventDefault();
  }
  let listWidth = $state(0);
</script>

<div class="outlook" class:has-selection={selected} bind:this={layout} bind:clientWidth={layoutWidth}
  style:--list-width={width === undefined ? undefined : width + "%"}>
  <div class="list-slot" bind:clientWidth={listWidth}>{@render messageList()}</div>
  <!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions (A focusable separator implements keyboard resizing.) -->
  <div class="separator" role="separator" tabindex="0" aria-orientation="vertical"
    aria-label={label} aria-valuemin={minimum} aria-valuemax={maximum}
    aria-valuenow={layoutWidth ? Math.round(listWidth / layoutWidth * 100) : minimum}
    bind:this={separator} onpointerdown={start} onpointermove={move} onkeydown={keydown}></div>
  {@render reader()}
</div>

<style>
  .list-slot { display: grid; min-width: 0; }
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
  @media (max-width: 900px) {
    .separator, .has-selection .list-slot { display: none; }
  }
</style>
