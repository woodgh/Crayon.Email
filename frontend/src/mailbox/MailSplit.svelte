<script lang="ts">
  import type { Snippet } from "svelte";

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
</script>

<div class="outlook" class:has-selection={selected} bind:clientWidth={layoutWidth}
  style:--list-width={width === undefined ? undefined : width + "%"}>
  <div class="list-slot" bind:clientWidth={listWidth}>{@render messageList()}</div>
  <ResizeHandle {label} min={20} max={70} step={2} value={layoutWidth ? listWidth / layoutWidth * 100 : 20}
    unitsPerPixel={layoutWidth ? 100 / layoutWidth : 0} change={next => width = next}/>
  {@render reader()}
</div>

<style>
  .list-slot { display: grid; min-width: 0; min-height: 0; }
  @media (max-width: 900px) {
    .outlook > :global(.separator), .has-selection .list-slot { display: none; }
  }
</style>
