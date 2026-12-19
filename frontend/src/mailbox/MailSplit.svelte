<script lang="ts">
  import { onMount, type Snippet } from "svelte";

  let { selected, label, messageList, reader }: {
    selected: boolean;
    label: string;
    messageList: Snippet;
    reader: Snippet;
  } = $props();

  import ResizeHandle from "../design/Widgets/ResizeHandle.svelte";
  let width = $state<number>();
  let layoutWidth = $state(0);
  let listWidth = $state(0);
  const widthKey = "crayon.mailbox.listWidthPercent";

  onMount(() => {
    try {
      const saved = Number(localStorage.getItem(widthKey));
      if (saved >= 20 && saved <= 70) width = saved;
    } catch {
      // Use the default layout when browser storage is unavailable.
    }
  });

  function resizeList(next: number) {
    width = next;
    try {
      localStorage.setItem(widthKey, String(next));
    } catch {
      // The current layout still supports resizing.
    }
  }
</script>

<div class="outlook" class:has-selection={selected} bind:clientWidth={layoutWidth}
  style:--list-width={width === undefined ? undefined : width + "%"}>
  <div class="list-slot" bind:clientWidth={listWidth}>{@render messageList()}</div>
  <ResizeHandle {label} min={20} max={70} step={2} value={layoutWidth ? listWidth / layoutWidth * 100 : 20}
    unitsPerPixel={layoutWidth ? 100 / layoutWidth : 0} change={resizeList}/>
  {@render reader()}
</div>

<style>
  .list-slot { display: grid; min-width: 0; min-height: 0; }
  @media (max-width: 900px) {
    .outlook > :global(.separator), .has-selection .list-slot { display: none; }
  }
</style>
