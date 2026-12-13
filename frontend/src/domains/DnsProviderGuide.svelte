<script lang="ts">
  import "../design/input-control.css";
  import Button from "../design/DesignButton.svelte";
  import Dropdown from "../design/DesignDropdownButton.svelte";

  import { guides, type Provider } from "./setupGuide";
  let { t, selected = $bindable(), busy, lookup }: { busy: boolean; lookup: () => void; t: (key: string) => string; selected: Provider } = $props();
  const options = $derived(Object.keys(guides).map(value => ({
    value, name: t("dnsProvider" + value),
  })));
</script>

<section class="stack" aria-label={t("dnsProvider")}>
  <div class="input-control provider-row" role="group" aria-label={t("dnsProvider")}>
    <Dropdown variant="quiet" size="small" menuAlign="start" {options} {selected} label={t("dnsProvider")}
    change={(value) => { if (Object.hasOwn(guides, value)) selected = value as Provider; }} />
    <Button variant="plain" size="small" disabled={busy} onclick={lookup}>{t("dnsLookup")}</Button>
  </div>
  {#if selected !== "Cloudflare"}<p>{t("dnsGuide" + selected)}</p>{/if}
</section>

<style>
  .provider-row { display: grid; grid-template-columns: minmax(0, 1fr) auto; min-height: var(--size-hit-touch); }
</style>
