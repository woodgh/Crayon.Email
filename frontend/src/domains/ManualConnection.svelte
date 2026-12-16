<script lang="ts">
  import {onMount} from "svelte";
  import {api, ApiError} from "../services/api";
  import Button from "../design/DesignButton.svelte";
  import Message from "../design/DesignMessage.svelte";
  import WizardRecords from "./WizardRecords.svelte";
  import SketchCard from "../design/Widgets/SketchCard.svelte";
  import ConnectChecklist from "./ConnectChecklist.svelte";
  import {overviewPolicyRows, recordResult, type Plan, type CheckedRecord, type RecordRow, type Policy} from "./setupGuide";
  import {verificationDelayMs} from "./verification-delay";
  let {domain,t,received = $bindable(false),folded = false,extra = []}: {domain:number; t:(key:string)=>string; received?:boolean;
    /** 원클릭 연결이 될 때: 레코드는 "직접 넣기" 안에 접고 상태만 보인다. 받기·보내기를 함께 확인한다. */
    folded?:boolean;
    /** 연결 상태 맨 위에 붙는 항목(예: 네임서버 변경). */
    extra?:{label:string; state:"done"|"checking"|"waiting"}[]} = $props();
  const endpoint = $derived("domains/" + domain + "/dns");
  let plan = $state<Plan>(), checks = $state<CheckedRecord[]>([]), ownership = $state("pending");
  let spf = $state<Policy>(), dmarc = $state<Policy>();
  let sending = $state(false), checking = $state(false), error = $state("");
  let active = false, attempts = 0, timer: ReturnType<typeof setTimeout>;
  const mx = $derived(plan?.records.find(row => row.kind === "MX"));
  $effect(() => { received = !!mx && recordResult(checks,mx)?.status === "verified" && ownership === "verified"; });
  const inbound = $derived([...(mx ? [mx] : []), ...(plan?.ownership ? [{...plan.ownership.record,status:ownership}] : [])]);
  const outbound: (RecordRow & {status?:string; statusKey?:string})[] = $derived(plan ? [...plan.records.filter(row => row.value.startsWith("v=DKIM1")), ...overviewPolicyRows(plan,{spf,dmarc})] : []);
  /** 값 없이 보이는 연결 상태: 받기 두 줄, 보내기를 켜면 세 줄이 더 붙는다. */
  const statusItems = $derived([
    ...(mx ? [{label: "checkMx", done: recordResult(checks,mx)?.status === "verified"}] : []),
    ...(plan ? [{label: "checkOwnership", done: ownership === "verified"}] : []),
    ...(sending && received ? outbound.map(row => ({label: "policy" in row && row.policy ? "check_" + row.policy : "check_dkim",
      done: ["verified","published"].includes((row.status ?? recordResult(checks,row)?.status) ?? "")})) : [])
  ].reduce((rows: {label: string; done: boolean}[], row) => {
    // DKIM은 두 줄(Ed25519, RSA)이지만 한 항목으로 보인다.
    const same = rows.find(item => item.label === row.label);
    if (same) same.done &&= row.done; else rows.push({...row});
    return rows;
  }, []).map(({label, done}) => ({label, state: done ? "done" as const : checking ? "checking" as const : "waiting" as const})));
  const complete = $derived(received && sending && outbound.length > 0 && outbound.every(row =>
    ["verified","published"].includes((row.status ?? recordResult(checks,row)?.status) ?? "")));
  async function verify() {
    if (!active || checking) return;
    clearTimeout(timer);
    checking = true;
    error = "";
    try {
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
  onMount(() => {active = true; sending = folded; void verify(); return () => {active = false; clearTimeout(timer);};});
</script>
{#if folded}
  <ConnectChecklist items={[...extra, ...statusItems]} {t}/>
  <details><summary>{t("connectManual")}</summary>
    {#if plan}<WizardRecords rows={[...inbound, ...outbound]} checked={checks} {t}/>{/if}
  </details>
{:else}
<h3>{t("connectReceive")}</h3>
{#if plan}<WizardRecords rows={inbound} checked={checks} {t}/>{/if}
{#if received}<p class="ready" role="status">{t("receiveReady")}</p>{/if}
{/if}
{#if received && !folded}
  {#if sending}<h3>{t("connectSend")}</h3><WizardRecords rows={outbound} checked={checks} {t}/>
  {:else}
    <SketchCard tone="yellow">
      <strong class="later">{t("connectSend")}</strong>
      <p>{t("connectSendLater")}</p>
      <span><Button variant="secondary" onclick={() => {sending = true; attempts = 0; void verify();}}>{t("connectSend")}</Button></span>
    </SketchCard>
  {/if}
{/if}
{#if complete && !folded}<p role="status">{t("connectionReady")}</p>{/if}
{#if error}<Message error text={t(error)}/>{/if}
{#if !folded}<Button variant="plain" icon="refresh" disabled={checking} onclick={verify}>{t(checking ? "dns_verifying" : "refreshDnsRecords")}</Button>{/if}

<style>
  h3, .later { margin: 0; font-family: var(--font-hand); font-size: var(--text-headline-size); line-height: var(--text-headline-line); }
  p { margin: 0; }
  details { display: grid; gap: var(--space-md); }
  .ready { color: var(--color-crayon-green-ink); font-family: var(--font-hand); font-weight: var(--text-body-bold-weight); font-size: var(--text-title-size); }
</style>
