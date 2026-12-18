<script lang="ts">
  import {onMount} from "svelte";
  import {api, ApiError} from "../services/api";
  import type {Domain} from "../services/domain-directory";
  import Card from "../design/DesignCard.svelte";
  import Dropdown from "../design/DesignDropdownButton.svelte";
  import Button from "../design/DesignButton.svelte";
  import Message from "../design/DesignMessage.svelte";
  import {pendingConnectionRecords} from "./setupGuide";
  import WizardRecords from "./WizardRecords.svelte";
  import ConnectSteps from "./ConnectSteps.svelte";
  let {selected, domains, t, connected}: {selected: Domain|null; domains: Domain[]; t:(key:string)=>string; connected:(d:Domain)=>Promise<void>} = $props();
  type Claim = {name:string; host:string; value:string};
  let requests = $state<Claim[]>([]), busy = $state(false), error = $state(""), loaded = $state(false);
  let steps = $state<ReturnType<typeof ConnectSteps>>();
  let checking = $state(false);
  let picked = $state("");
  const names = $derived([...new Set([...(selected ? [selected.name] : []), ...domains.map(d => d.name), ...requests.map(r => r.name)])]);
  const currentName = $derived(names.includes(picked) ? picked : selected?.name ?? names[0]);
  const currentDomain = $derived(selected?.name === currentName ? selected : domains.find(d => d.name === currentName));
  const pending = $derived(requests.some(request => request.name === currentName));
  async function load() {
    error = "";
    try { requests = await api<Claim[]>("domain-requests"); loaded = true; }
    catch(e) { error = e instanceof ApiError ? e.code : "network"; }
  }
  async function verify(name: string) {
    busy = true; error = "";
    try {
      const {id} = await api<{id:number}>("domain-requests/"+encodeURIComponent(name)+"/verify","POST",{});
      requests = requests.filter(row => row.name !== name);
      await connected({id,name,active:true});
    } catch(e) { error = e instanceof ApiError ? e.code : "network"; }
    finally { busy = false; }
  }
  onMount(() => { void load(); });
</script>

{#if currentName}
  <header class="connection-heading">
    <h2><Dropdown variant="quiet" icon="dns" menuAlign="start" label={currentName} selected={currentName} disabled={busy}
      options={names.map(name => ({ value: name, name }))} change={name => picked = name}/></h2>
    <Button variant="plain" size="small" icon="refresh" label={currentName + " · " + t("refreshDnsRecords")}
      disabled={busy || checking} onclick={() => pending ? verify(currentName!) : steps?.refresh()}/>
  </header>
{/if}
{#each requests.filter(request => request.name === currentName) as request (request.name)}
  {@const records = pendingConnectionRecords(request.name)}
  <Card borderless flush>
    <div class="record-sections">
    <p>{t("domainClaimHelp")}</p>
    <WizardRecords heading={t("dnsOwnership")} group="ownership" domain={request.name} {t} checked={[]} rows={[{
      kind: "TXT", fqdn: request.host, relative_name: "_crayon-claim",
      value: request.value, priority: null,
    }]}/>
    <WizardRecords heading={t("connectReceive")} group="receive" domain={request.name} rows={records.receive} checked={[]} {t}/>
    <WizardRecords heading={t("domainMailSend")} group="send" domain={request.name} rows={records.send} checked={[]} {t}/>
    <p>{t("pendingMailPolicies")}</p>
    </div>
  </Card>
{/each}
{#if currentDomain}
  {#key currentDomain.id}<ConnectSteps bind:this={steps} externalRefresh bind:checking name={currentDomain.name} domain={currentDomain.id} {t}/>{/key}
{:else if loaded && !names.length}<p>{t("emptyOwnDomains")}</p>{/if}
{#if error}<Message error text={t(error)}/>{#if !loaded}<Button onclick={load}>{t("retry")}</Button>{/if}{/if}

<style>
  .connection-heading { display: flex; align-items: center; justify-content: space-between; gap: var(--space-sm); }
  .record-sections { display: grid; grid-template-columns: minmax(0, 1fr); gap: var(--space-lg); }
  h2 { margin: 0; min-width: 0; }
</style>
