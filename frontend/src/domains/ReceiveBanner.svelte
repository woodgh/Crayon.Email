<script lang="ts">
  import {onMount} from "svelte";
  import Badge from "../design/DesignBadge.svelte";
  import {api} from "../services/api";
  import type {Plan} from "./setupGuide";
  let {domain,t}:{domain:number;t:(key:string)=>string}=$props();
  let verifiedDomain=$state("");
  onMount(() => {
    void api<Plan>("domains/"+domain+"/dns").then(plan => {
      const mx = plan.records.findIndex(row => row.kind === "MX");
      if (plan.active && plan.ownership?.verified_at && plan.verification?.results[mx]?.status === "verified")
        verifiedDomain = plan.domain;
    }).catch(() => {});
  });
</script>
{#if verifiedDomain}<p role="status"><Badge tone="success" icon="check">{verifiedDomain} · {t("receiveReady")}</Badge></p>{/if}
