<script lang="ts">
  import Icon from "../design/DesignIcon.svelte";

  import { faviconVersions } from "./favicon";

  let { name, domainId, large = false }: { name: string; domainId?: number; large?: boolean } = $props();
  const host = $derived(name.trim().toLowerCase().replace(/\.$/, ""));
  const source = $derived.by(() => {
    if (domainId) return "/api/domains/" + domainId + "/favicon?name=" + encodeURIComponent(host) + "&v=" + ($faviconVersions[domainId] ?? 0);
    if (host.length > 253 || !/^(?:[a-z0-9](?:[a-z0-9-]{0,61}[a-z0-9])?\.)+[a-z][a-z0-9-]*$/.test(host)) return "";
    return "/api/domain-favicon/" + encodeURIComponent(host);
  });
  let loadedSource = $state("");
</script>

{#if !source || loadedSource !== source}<Icon name="domains" {large}/>{/if}
{#if source}
  {#key source}
    {@const requested = source}
    <img src={requested} alt="" hidden={loadedSource !== requested}
      onload={() => { if (source === requested) loadedSource = requested; }}
      onerror={() => { if (source === requested) loadedSource = ""; }}/>
  {/key}
{/if}

<style>
  img { width: 100%; height: 100%; object-fit: cover; }
</style>
