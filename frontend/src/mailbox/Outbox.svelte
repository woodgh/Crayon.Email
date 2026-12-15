<script lang="ts">
  import DesignMessage from "../design/DesignMessage.svelte";
  import { onMount } from "svelte";
  import Pagination from "../design/Widgets/Pagination.svelte";
  import MailRow from "../design/Widgets/MailRow.svelte";
  import { api, ApiError, type Page } from "../services/api";

  let { domain, lang, t }: { domain: string; lang: string; t: (key:string)=>string } = $props();
  type Delivery = { id:number; sender:string; recipient:string; created:number; state:"pending"|"sending" };
  let page = $state<Page<Delivery>>({items:[], next:null});
  let cursors = $state([0]), busy = $state(true), error = $state("");

  async function load(history: number[]) {
    busy = true;
    error = "";
    try {
      const query = new URLSearchParams({state:"active", limit:"10", after:String(history[history.length-1])});
      if (domain) query.set("domain", domain);
      page = await api<Page<Delivery>>("account/queue?" + query);
      cursors = history;
    } catch (e) {
      error = e instanceof ApiError ? e.code : "network";
    } finally { busy = false; }
  }
  /** 첫 쪽부터 다시 불러온다(바깥 머리의 새로 고침 단추). */
  export function reload() { void load([0]); }
  onMount(() => { void load([0]); });
</script>

{#if error}<DesignMessage error text={t(error)}/>
{:else if busy}<!-- The shared loading indicator is shown while the request is pending. -->
{:else if !page.items.length}<p class="folder-empty">{t("emptyFolder")}</p>
{:else}
  <ul class="messages">
    {#each page.items as entry (entry.id)}
      <li><MailRow icon="clock" primary={entry.recipient} secondary={entry.sender + " · " + t("queueShort_" + entry.state)}
        time={new Date(entry.created*1000).toLocaleString(lang)} datetime={new Date(entry.created*1000).toISOString()}/></li>
    {/each}
  </ul>
{/if}
{#if !error}<div class="pagination"><Pagination page={cursors.length} hasPrevious={cursors.length > 1} hasNext={page.next !== null} disabled={busy} {lang}
  label={t("folderOutbox")} previousLabel={t("queuePrevious")} nextLabel={t("queueNext")}
  previous={()=>load(cursors.slice(0,-1))} next={()=>load([...cursors,page.next!])}/></div>{/if}
