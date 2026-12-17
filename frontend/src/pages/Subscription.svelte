<script lang="ts">
  import {onMount} from "svelte";
  import {api} from "../services/api";
  import Card from "../design/DesignCard.svelte";
  import Button from "../design/DesignButton.svelte";

  let {t}: {t:(key:string)=>string} = $props();
  let paid = $state(false), busy = $state(true), failed = $state(false);
  async function load() {
    busy = true;
    failed = false;
    try { paid = (await api<{paid:boolean}>("account/subscription")).paid; }
    catch { failed = true; }
    finally { busy = false; }
  }
  async function openBilling() {
    busy = true;
    try {
      const {url} = await api<{url:string}>("account/subscription/session", "POST", {});
      window.location.assign(url);
    } catch { busy = false; failed = true; }
  }
  onMount(() => { void load(); });
</script>

<Card borderless icon="limits" title={t("userSubscription")}>
  <p role="status">{t(busy ? "loading" : failed ? "billingUnavailable" : paid ? "landingPlanProName" : "landingPlanFreeName")}</p>
  {#if !busy}
    <div><Button onclick={failed ? load : openBilling}>{t(failed ? "retry" : paid ? "billingManage" : "landingPlanProAction")}</Button></div>
  {/if}
</Card>
