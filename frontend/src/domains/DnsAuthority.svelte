<script lang="ts">
  import {api} from "../services/api";
  let {name, t, provider = $bindable("")}: {name:string; t:(key:string)=>string; provider?:string} = $props();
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
  <p>{provider === "Generic" ? t("dnsGuideGeneric") : t("authorityHelp").replace("{provider}",provider)}</p>
{/if}
