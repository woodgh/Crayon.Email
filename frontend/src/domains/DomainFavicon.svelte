<script lang="ts">
  import { apiUrl, usingCloud } from "../services/cloudAuth";
  import Icon from "../design/DesignIcon.svelte";

  import { faviconVersions, monochromeTone } from "./favicon";

  let { name, domainId, large = false }: { name: string; domainId?: number; large?: boolean } = $props();
  const host = $derived(name.trim().toLowerCase().replace(/\.$/, ""));
  const source = $derived.by(() => {
    if (domainId) return apiUrl("domains/") + domainId + "/favicon?name=" + encodeURIComponent(host) + "&v=" + ($faviconVersions[domainId] ?? 0);
    if (host.length > 253 || !/^(?:[a-z0-9](?:[a-z0-9-]{0,61}[a-z0-9])?\.)+[a-z][a-z0-9-]*$/.test(host)) return "";
    return apiUrl("domain-favicon/") + encodeURIComponent(host);
  });
  let tone = $state<"dark" | "light">();
  let loadedSource = $state("");
</script>

{#if !source || loadedSource !== source}<Icon name="domains" {large}/>{/if}
{#if source}
  {#key source}
    {@const requested = source}
    <img crossorigin={usingCloud() ? "use-credentials" : undefined} data-tone={tone} src={requested} alt="" hidden={loadedSource !== requested}
      onload={event => {
        if (source !== requested || !(event.currentTarget instanceof HTMLImageElement)) return;
        loadedSource = requested;
        try { tone = monochromeTone(event.currentTarget); }
        catch { tone = undefined; }
      }}
      onerror={() => { if (source === requested) loadedSource = ""; }}/>
  {/key}
{/if}

<style>
  img { width: 100%; height: 100%; object-fit: cover; }
  :global(html[data-theme="dark"]) img[data-tone="dark"],
  :global(html[data-theme="light"]) img[data-tone="light"] { filter: invert(1); }
  @media (prefers-color-scheme: dark) {
    :global(html:not([data-theme])) img[data-tone="dark"] { filter: invert(1); }
  }
  @media (prefers-color-scheme: light) {
    :global(html:not([data-theme])) img[data-tone="light"] { filter: invert(1); }
  }
</style>
