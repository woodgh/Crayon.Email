<script lang="ts">
  import DesignMessage from "../design/DesignMessage.svelte";
  import {onDestroy} from "svelte";
  import Button from "../design/DesignButton.svelte";
  import Icon from "../design/DesignIcon.svelte";
  import SketchCard from "../design/Widgets/SketchCard.svelte";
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
  function status(row:RecordRow & {status?:string}) {
    return row.status ?? recordResult(checked,row)?.status ?? "pending";
  }
  onDestroy(()=>clearTimeout(timer));
</script>
{#if include}<p>{t("serviceSpfHelp")} <code>{include}</code></p>{/if}
<p>{t("wizardCopyHelp")}</p>
<ol class="records">
  {#each rows as row}
    {@const state=status(row)}
    {@const done=state==="verified"||state==="published"}
    <li>
      <SketchCard tone={done ? "green" : "white"}>
        <div class="head">
          <span class="kind">{row.kind}{row.policy ? " · " + row.policy.toUpperCase() : ""}</span>
          <span class="status" class:done>{#if done}<Icon name="check" />{/if}{t(row.statusKey ?? ("dns_"+state))}</span>
        </div>
        <dl>
          {#each [["dnsRelative", row.relative_name || row.fqdn], ["dnsValue", row.value]] as [label, value], j}
            {@const key=JSON.stringify([row.kind,row.fqdn,row.value,j])}
            <dt>{t(label)}</dt>
            <dd>{#if value}<span class="copy" class:copied={copied===key}><Button variant="plain" size="small" code width="fill" icon={copied===key?"check":"copy"} onclick={()=>copy(key,value)}>{value}</Button></span>{:else}—{/if}</dd>
          {/each}
          {#if row.priority != null}<dt>{t("dnsPriority")}</dt><dd class="plain">{row.priority}</dd>{/if}
        </dl>
      </SketchCard>
    </li>
  {/each}
</ol>
<DesignMessage text={notice ? t(notice) : ""}/>
<style>
  p { margin: 0; }
  .records { display: grid; gap: var(--space-lg); margin: 0; padding: 0; list-style: none; }
  .head { display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: var(--space-sm); }
  .kind { font-family: var(--font-hand); font-weight: var(--text-body-bold-weight); font-size: var(--text-headline-size); line-height: var(--text-headline-line); }
  .status {
    display: inline-flex;
    align-items: center;
    gap: var(--space-xs);
    padding: 0 var(--space-sm);
    border: var(--size-rim) solid var(--color-border-strong);
    border-radius: var(--hand-radius-control);
    background: var(--color-crayon-yellow-soft);
    font-family: var(--font-hand);
    font-weight: var(--text-body-bold-weight);
    font-size: var(--text-title-size);
  }
  .status.done { background: var(--color-crayon-green); }
  dl { display: grid; grid-template-columns: auto minmax(0, 1fr); align-items: center; gap: var(--space-xs) var(--space-md); margin: 0; }
  dt { color: var(--color-text-secondary); font-size: var(--text-caption-size); }
  dd { margin: 0; min-width: 0; }
  dd.plain { font-family: var(--font-family-mono); padding-inline: var(--space-sm); }
  .copy { display: flex; min-width: 0; }
  .copy :global(button) { cursor: copy; justify-content: flex-start; }
  .copy.copied :global(svg) { color: var(--color-success); }
</style>
