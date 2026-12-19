<script lang="ts">
  let { label, kakao = false }: { label: string; kakao?: boolean } = $props();
  let width = $state(0);
  const fits = $derived(width >= 728);
</script>

{#if kakao}
  <div class="banner" bind:clientWidth={width}>
    {#if fits}<iframe class="kakao" src="/ads/kakao" title={label} sandbox="allow-scripts allow-popups allow-popups-to-escape-sandbox" referrerpolicy="origin"></iframe>{/if}
  </div>
{:else}
<iframe src="/ads/frame" title={label} sandbox="allow-scripts" referrerpolicy="no-referrer"></iframe>

{/if}

<style>
  .banner { width: 100%; }
  iframe.kakao { width: 728px; height: 90px; margin-inline: auto; }
  iframe { display: block; width: 100%; height: calc(var(--space-xxxl) * 2); border: 0; }
</style>
