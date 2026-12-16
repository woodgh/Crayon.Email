<script lang="ts">
  import {onMount} from "svelte";
  import {api, ApiError} from "../services/api";
  import Button from "../design/DesignButton.svelte";
  import Message from "../design/DesignMessage.svelte";
  import WizardRecords from "./WizardRecords.svelte";
  import {overviewPolicyRows, recordResult, type Plan, type CheckedRecord, type RecordRow, type Policy} from "./setupGuide";
  import {verificationDelayMs} from "./verification-delay";
  let {domain,t,sending = $bindable(false)}: {sending?:boolean; domain:number; t:(key:string)=>string} = $props();
  const endpoint = $derived("domains/" + domain + "/dns");
  let plan = $state<Plan>(), checks = $state<CheckedRecord[]>([]), ownership = $state("pending");
  let spf = $state<Policy>(), dmarc = $state<Policy>();
  let checking = $state(false), error = $state("");
  let signingPrepared = false;
  let active = false, attempts = 0, timer: ReturnType<typeof setTimeout>;
  const mx = $derived(plan?.records.find(row => row.kind === "MX"));
  const received = $derived(!!mx && recordResult(checks,mx)?.status === "verified" && ownership === "verified");
  const inbound = $derived([...(mx ? [mx] : []), ...(plan?.ownership ? [{...plan.ownership.record,status:ownership}] : [])]);
  const outbound: (RecordRow & {status?:string; statusKey?:string})[] = $derived(plan ? [...plan.records.filter(row => row.value.startsWith("v=DKIM1")), ...overviewPolicyRows(plan,{spf,dmarc})] : []);
  const complete = $derived(received && sending && outbound.length > 0 && outbound.every(row =>
    ["verified","published"].includes((row.status ?? recordResult(checks,row)?.status) ?? "")));
  async function verify() {
    if (!active || checking) return;
    clearTimeout(timer);
    checking = true;
    error = "";
    try {
      if (sending && !signingPrepared) {
        await api(endpoint + "/signing-records","POST");
        plan = await api<Plan>(endpoint);
        signingPrepared = true;
      }
      if (!plan) plan = await api<Plan>(endpoint);
      if (!plan.ownership) plan.ownership = await api(endpoint + "/ownership","POST");
      const [verified, proof] = await Promise.all([
        api<CheckedRecord[]>(endpoint + "/verify","POST"),
        api<{status:string}>(endpoint + "/ownership/verify","POST")
      ]);
      checks = verified;
      ownership = proof.status;
      if (sending) [spf,dmarc] = await Promise.all([
        api<Policy>(endpoint + "/spf","POST",{direct_senders:[]}),api<Policy>(endpoint + "/dmarc","POST")
      ]);
    } catch (e) { error = e instanceof ApiError ? e.code : "network"; }
    finally {
      checking = false;
      if (active && (!received || (sending && !complete))) timer = setTimeout(verify,verificationDelayMs(++attempts));
    }
  }
  onMount(() => {active = true; void verify(); return () => {active = false; clearTimeout(timer);};});
</script>
<h3>{t("connectReceive")}</h3>
{#if plan}<WizardRecords rows={inbound} checked={checks} {t}/>{/if}
{#if received}
  <p role="status">{t("receiveReady")}</p>
  {#if sending}<h3>{t("connectSend")}</h3><WizardRecords rows={outbound} checked={checks} {t}/>
  {:else}<Button variant="secondary" onclick={() => {sending = true; attempts = 0; void verify();}}>{t("connectSend")}</Button>{/if}
{/if}
{#if complete}<p role="status">{t("connectionReady")}</p>{/if}
{#if error}<Message error text={t(error)}/>{/if}
<Button variant="plain" icon="refresh" disabled={checking} onclick={verify}>{t(checking ? "dns_verifying" : "refreshDnsRecords")}</Button>
