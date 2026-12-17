<script lang="ts">
  import {api} from "../services/api";
  import SketchCard from "../design/Widgets/SketchCard.svelte";
  let {name, t, provider = $bindable(""), oneClick = false, note = ""}: {name:string; t:(key:string)=>string; provider?:string;
    /** 원클릭 승인이 될 때: 레코드를 직접 넣으라는 안내 대신 승인 안내를 보인다. */
    oneClick?:boolean;
    /** 안내 문장 키를 직접 고를 때({provider}는 업체 이름으로 바뀐다). */
    note?:string} = $props();
  const networks: Record<string,string> = {
    "cloudflare.com":"Cloudflare", "gabia.co.kr":"Gabia", "gabia.net":"Gabia", "gabia.com":"Gabia",
    "whoisdomain.kr":"Whois", "whois.co.kr":"Whois", "cafe24.com":"Cafe24", "cafe24.co.kr":"Cafe24", "porkbun.com":"Porkbun"
  };
  $effect(() => {
    const domain = name.trim().toLowerCase().replace(/\.$/, "");
    provider = "";
    if (!/^[a-z0-9-]+(?:\.[a-z0-9-]+)+$/.test(domain)) return;
    let active = true;
    const timer = setTimeout(async () => {
      const servers = await api<string[]>("dns/nameservers/" + encodeURIComponent(domain)).catch(() => []);
      if (active) provider = Object.entries(networks).find(([suffix]) =>
        servers.some(ns => ns.toLowerCase().replace(/\.$/, "").endsWith("." + suffix)))?.[1] ?? "Generic";
    }, 400);
    return () => { active = false; clearTimeout(timer); };
  });
</script>
{#if provider}
  <SketchCard tone="blue">
    {#if provider !== "Generic"}<strong class="provider">{provider}</strong>{/if}
    <p>{note || oneClick ? t(note || "authorityOneClick").replaceAll("{provider}",provider === "Generic" ? t("dnsProvider") : provider) : t("manualDnsInstruction")}</p>
  </SketchCard>
{/if}

<style>
  .provider { font-family: var(--font-hand); font-size: var(--text-headline-size); line-height: var(--text-headline-line); }
  p { margin: 0; }
</style>
