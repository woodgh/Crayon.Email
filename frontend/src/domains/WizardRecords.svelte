<script lang="ts">
  import DesignMessage from "../design/DesignMessage.svelte";
  import DesignTable from "../design/DesignTable.svelte";
  import {onDestroy} from "svelte";
  import Button from "../design/DesignButton.svelte";
  import {copyText} from "../services/clipboard";
  import {recordResult, type CheckedRecord, type RecordRow} from "./setupGuide";
  let {rows, checked, t, include}: {include?:string|null; rows:(RecordRow & {status?:string; policy?:string; statusKey?:string})[]; checked:CheckedRecord[]; t:(key:string)=>string}=$props();
  let copied=$state(""), notice=$state(""), timer:ReturnType<typeof setTimeout>;
  async function copy(key:string, value:string){
    const result=await copyText(value);
    clearTimeout(timer);
    notice=result;
    copied=result==="dnsCopied"?key:"";
    timer=setTimeout(()=>{copied="";notice="";},1800);
  }
  onDestroy(()=>clearTimeout(timer));
</script>
{#if include}<p>{t("serviceSpfHelp")} <code>{include}</code></p>{/if}
<p>{t("wizardCopyHelp")}</p>
<DesignTable>
  <table><thead><tr>{#each ["wizardType","dnsRelative","dnsValue","dnsPriority","wizardStatus"] as label}<th scope="col">{t(label)}</th>{/each}</tr></thead>
    <tbody>{#each rows as row}
      <tr><td>{row.kind}{row.policy ? " · " + row.policy.toUpperCase() : ""}</td>{#each [row.relative_name || row.fqdn,row.value] as value,j}
        {@const key=JSON.stringify([row.kind,row.fqdn,row.value,j])}
        <td>{#if value}<span class="copy-cell" class:copied={copied===key} title={value}>
          <Button variant="plain" size="small" icon={copied===key?"check":"copy"} onclick={()=>copy(key,value)}>{value}</Button>
        </span>{:else}—{/if}</td>
      {/each}<td>{row.priority??"—"}</td><td>{t(row.statusKey ?? ("dns_"+(row.status??recordResult(checked,row)?.status??"pending")))}</td></tr>
    {/each}</tbody>
  </table>
</DesignTable>
<DesignMessage text={notice ? t(notice) : ""}/>
<style>
  td, th { padding: var(--space-sm); }
  .copy-cell{display:inline-flex;max-width:calc(var(--space-xxxl)*6);vertical-align:middle}
  .copy-cell :global(button){cursor:copy}
  .copy-cell.copied :global(svg){color:var(--color-success)}
  p{margin:0}
</style>
