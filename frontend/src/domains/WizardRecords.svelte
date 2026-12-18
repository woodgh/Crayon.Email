<script lang="ts">
  import DesignMessage from "../design/DesignMessage.svelte";
  import {onDestroy} from "svelte";
  import Button from "../design/DesignButton.svelte";
  import Icon from "../design/DesignIcon.svelte";
  import Table from "../design/DesignTable.svelte";
  import {copyText} from "../services/clipboard";
  import {recordResult, type CheckedRecord, type RecordRow} from "./setupGuide";
  import {sectionZone} from "./sectionZone";
  let {rows, checked, t, include, heading, domain = "", group, ttl}: {heading?:string; domain?:string; group?:string; ttl?:number; include?:string|null; rows:(RecordRow & {status?:string; policy?:string; statusKey?:string})[]; checked:CheckedRecord[]; t:(key:string)=>string}=$props();
  const zone = $derived(heading && domain ? sectionZone(domain, rows, ttl) : "");
  function download() {
    if (!zone) return;
    const link = document.createElement("a");
    const url = URL.createObjectURL(new Blob([zone], {type:"text/plain;charset=utf-8"}));
    link.href = url;
    link.download = domain + "-" + group + ".zone";
    document.body.append(link);
    link.click();
    link.remove();
    setTimeout(() => URL.revokeObjectURL(url), 1000);
  }
  const showPriority = $derived(rows.some(row => row.priority != null));
  let copied=$state(""), notice=$state(""), timer:ReturnType<typeof setTimeout>;
  async function copy(key:string, value:string){
    const result=await copyText(value);
    clearTimeout(timer);
    notice=result;
    copied=result==="dnsCopied"?key:"";
    timer=setTimeout(()=>{copied="";notice="";},1800);
  }
  function status(row:RecordRow & {status?:string}) {
    return row.status ?? recordResult(checked,row)?.status ?? "pending";
  }
  onDestroy(()=>clearTimeout(timer));
</script>
{#if heading}
  <header><h3>{heading}</h3><Button variant="plain" size="small" icon="download" label={heading + " · " + t("dnsExport")} disabled={!zone} onclick={download}/></header>
{/if}
{#if rows.length}
{#if include}<p>{t("serviceSpfHelp")} <code>{include}</code></p>{/if}
<p>{t("wizardCopyHelp")}</p>
<Table fitRows>
  <table aria-label={t("dnsRecords")}>
    <thead><tr>
      <th scope="col">{t("wizardStatus")}</th>
      <th scope="col">{t("wizardType")}</th>
      <th scope="col">{t("dnsRelative")}</th>
      <th scope="col" class="value-heading">{t("dnsValue")}</th>
      {#if showPriority}<th scope="col">{t("dnsPriority")}</th>{/if}
    </tr></thead>
    <tbody>
      {#each rows as row}
        {@const state = status(row)}
        {@const done = state === "verified" || state === "published"}
        <tr>
          <td><span class:done>{#if done}<span role="img" aria-label={t(row.statusKey ?? ("dns_" + state))} title={t(row.statusKey ?? ("dns_" + state))}><Icon name="check" /></span>{:else}{t(row.statusKey ?? ("dns_" + state))}{/if}</span></td>
          <td>{row.kind}{row.policy ? " · " + row.policy.toUpperCase() : ""}</td>
          {#each [row.relative_name || row.fqdn, row.value] as value, column}
            {@const key = JSON.stringify([row.kind, row.fqdn, row.value, column])}
            <td class:record-value={column === 1} title={value || undefined}>{#if value}<Button variant="plain" size="small" code icon={copied === key ? "check" : "copy"} onclick={() => copy(key, value)}>{value}</Button>{:else}—{/if}</td>
          {/each}
          {#if showPriority}<td>{row.priority ?? "—"}</td>{/if}
        </tr>
      {/each}
    </tbody>
  </table>
</Table>
<DesignMessage text={notice ? t(notice) : ""}/>
{/if}
<style>
  header { display: flex; align-items: center; justify-content: space-between; gap: var(--space-sm); }
  h3 { margin: 0; font-family: var(--font-hand); font-size: var(--text-headline-size); line-height: var(--text-headline-line); }
  p { margin: 0; }
  th, td { white-space: nowrap; padding: var(--space-xs) var(--space-sm); font-size: var(--text-caption-size); }
  td :global(.DesignButton.code .label) { white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  th:not(.value-heading) { width: 1%; }
  .record-value { min-inline-size: 16ch; max-inline-size: 0; }
  .record-value :global(button) { max-inline-size: 100%; }
  td :global(.DesignButton.code) { min-height: var(--size-icon); font-size: inherit; padding: 0; cursor: copy; }
  .done { color: var(--color-success); }
</style>
