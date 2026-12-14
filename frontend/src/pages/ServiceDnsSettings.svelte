<script lang="ts">
  import {onMount} from "svelte";
  import {api} from "../services/api";
  import type {ServiceDns} from "../domains/setupGuide";
  import Card from "../design/DesignCard.svelte";
  import Field from "../design/DesignTextField.svelte";
  import Button from "../design/DesignButton.svelte";
  let {t, busy, act}: {t:(key:string)=>string; busy:boolean; act:(fn:()=>Promise<void>)=>Promise<void>} = $props();
  let domain = $state(""), mx = $state(""), ready = $state(false);
  async function load() {
    const value = await api<ServiceDns | null>("system/service-dns");
    domain = value?.domain ?? "";
    mx = value?.mx ?? "";
    ready = true;
  }
  onMount(() => { void load().catch(() => act(load)); });
  async function save() {
    await api("system/service-dns", "PUT", domain.trim() ? {domain:domain.trim(), mx:mx.trim()} : null);
    await load();
  }
</script>
<Card title={t("serviceDnsTitle")} icon="dns">
  <form onsubmit={e => { e.preventDefault(); void act(save); }}>
    <p>{t("serviceDnsHelp")}</p>
    <Field label={t("serviceDomain")} bind:value={domain} required={!!mx.trim()} disabled={!ready || busy}/>
    <Field label={t("dnsHost")} bind:value={mx} required={!!domain.trim()} disabled={!ready || busy}/>
    {#if domain.trim()}<code>_spf.{domain.trim()}</code>{/if}
    <Button type="submit" disabled={!ready || busy}>{t("saveDomainProfile")}</Button>
  </form>
</Card>
