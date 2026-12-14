<script lang="ts">
  import "../design/input-control.css";
  import Dropdown from "../design/DesignDropdownButton.svelte";

  import { guides, type Provider } from "./setupGuide";
  let { t, selected = $bindable() }: { t: (key: string) => string; selected: Provider } = $props();
  const options = $derived(Object.keys(guides).map(value => ({
    value, name: t("dnsProvider" + value),
  })));
</script>

<section class="stack" aria-label={t("dnsProvider")}>
  <div class="input-control provider-row" role="group" aria-label={t("dnsProvider")}>
    <Dropdown variant="quiet" size="small" menuAlign="start" {options} {selected} label={t("dnsProvider")}
    change={(value) => { if (Object.hasOwn(guides, value)) selected = value as Provider; }} />
  </div>
  {#if selected !== "Cloudflare"}<p>{t("dnsGuide" + selected)}</p>{/if}
</section>

<style>
  .provider-row { display: grid; grid-template-columns: minmax(0, 1fr); }
</style>
