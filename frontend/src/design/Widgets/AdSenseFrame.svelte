<script lang="ts">
  let { label }: { label: string } = $props();
</script>

<iframe src="/ads/frame" title={label} sandbox="allow-scripts" referrerpolicy="no-referrer"></iframe>

<style>
  iframe { display: block; width: 100%; height: calc(var(--space-xxxl) * 2); border: 0; }
</style>
