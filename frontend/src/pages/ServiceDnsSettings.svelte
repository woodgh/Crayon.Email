<script lang="ts">
  import {onMount} from "svelte";
  import {api} from "../services/api";
  import type {ServiceDns} from "../domains/setupGuide";
  import Card from "../design/DesignCard.svelte";
  import Field from "../design/DesignTextField.svelte";
  import Button from "../design/DesignButton.svelte";
  let {t, busy, act}: {t:(key:string)=>string; busy:boolean; act:(fn:()=>Promise<void>)=>Promise<void>} = $props();
  let domain = $state(""), mx = $state(""), ready = $state(false);
  /** 원클릭 연결(Domain Connect) 상태. Cloudflare가 템플릿을 켰는지 서버가 확인한 결과다. */
  type OneClick = {key_configured: boolean; active: boolean; checked_at: number | null};
  let oneClick = $state<OneClick | null>(null);
  async function load() {
    const value = await api<ServiceDns | null>("system/service-dns");
    domain = value?.domain ?? "";
    mx = value?.mx ?? "";
    ready = true;
  }
  onMount(() => {
    void load().catch(() => act(load));
    api<OneClick>("system/domain-connect").then(value => oneClick = value).catch(() => {});
  });
  const oneClickText = $derived(!oneClick ? "" : !oneClick.key_configured ? "oneClickNoKey"
    : oneClick.active ? "oneClickActive" : oneClick.checked_at ? "oneClickWaiting" : "oneClickUnknown");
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
  {#if oneClick}<p class="one-click" class:active={oneClick.active && oneClick.key_configured}>{t("oneClickLabel")} · {t(oneClickText)}</p>{/if}
</Card>
<style>
  .one-click {
    margin: var(--space-md) 0 0;
    color: var(--color-text-secondary);
  }
  .one-click.active {
    color: var(--color-crayon-green-ink);
  }
</style>
