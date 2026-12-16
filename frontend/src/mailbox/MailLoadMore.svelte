<script lang="ts">
  import { onMount } from "svelte";
  let { load, label }: { load: () => void; label: string } = $props();
  let marker: HTMLDivElement;
  onMount(() => {
    const observer = new IntersectionObserver(entries => {
      if (entries.some(entry => entry.isIntersecting)) {
        observer.disconnect();
        load();
      }
    }, { root: marker.closest(".list-pane"), rootMargin: "0px 0px 32px" });
    observer.observe(marker);
    return () => observer.disconnect();
  });
</script>

<div bind:this={marker} role="status" aria-label={label}></div>

<style>
  div { flex: none; min-height: var(--size-border); }
</style>
