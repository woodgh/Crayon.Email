<script lang="ts">
  import { onMount } from "svelte";
  let { domain, secret = $bindable(""), t }: {
    domain: string; secret?: string; t: (key: string) => string;
  } = $props();
  let value = $state("");
  const normalized = $derived(domain.trim().toLowerCase().replace(/\.+$/, ""));
  const hex = (bytes: Uint8Array) => Array.from(bytes, byte => byte.toString(16).padStart(2, "0")).join("");
  onMount(() => {
    if (!secret) secret = hex(crypto.getRandomValues(new Uint8Array(32)));
  });
  $effect(() => {
    const input = new TextEncoder().encode(`crayon-claim-v1:${normalized}:${secret}`);
    let current = true;
    value = "";
    if (normalized && secret) void crypto.subtle.digest("SHA-256", input).then(digest => {
      if (current) value = "crayon-claim=" + hex(new Uint8Array(digest));
    });
    return () => { current = false; };
  });
</script>

{#if value}
  <section aria-label={t("dnsOwnership")}>
    <strong>{t("dnsOwnership")}</strong>
    <p>{t("domainClaimHelp")}</p>
    <code>_crayon-claim.{normalized}.</code>
    <code>{value}</code>
  </section>
{/if}

<style>
  section { display: grid; gap: var(--space-xs); min-width: 0; }
  p { margin: 0; }
  code { overflow-wrap: anywhere; user-select: all; }
</style>
