<script lang="ts">
  import DesignMessage from "../design/DesignMessage.svelte";
  import { onMount } from "svelte";
  import MailLoadMore from "./MailLoadMore.svelte";
  import BottomSheet from "../design/Widgets/BottomSheet.svelte";
  import MailRow from "../design/Widgets/MailRow.svelte";
  import { api, ApiError, type Page } from "../services/api";

  let { domain, lang, t }: { domain: string; lang: string; t: (key:string)=>string } = $props();
  type Delivery = { id:number; sender:string; recipient:string; created:number; state:"pending"|"sending" };
  let page = $state<Page<Delivery>>({items:[], next:null});
  let selected = $state<Delivery>();
  let detailsOpen = $state(false);
  let version = 0;
  let busy = $state(true), error = $state("");

  async function load(append = false) {
    if (append && (busy || page.next === null)) return;
    const request = ++version;
    if (!append) page = {items: [], next: null};
    busy = true;
    error = "";
    try {
      const query = new URLSearchParams({state:"active", limit:"10", after:String(page.next ?? 0)});
      if (domain) query.set("domain", domain);
      const result = await api<Page<Delivery>>("account/queue?" + query);
      if (request !== version) return;
      page = { items: [...page.items, ...result.items], next: result.next };
    } catch (e) {
      if (request === version) error = e instanceof ApiError ? e.code : "network";
    } finally { if (request === version) busy = false; }
  }
  /** 첫 쪽부터 다시 불러온다(바깥 머리의 새로 고침 단추). */
  export function reload() { if (!busy) return load(); }
  onMount(() => { void load(); });
</script>

{#if page.items.length}
  <ul class="messages">
    {#each page.items as entry (entry.id)}
      <li><MailRow icon="clock" primary={entry.recipient} secondary={entry.sender + " · " + t("queueShort_" + entry.state)}
        onclick={() => { selected = entry; detailsOpen = true; }}
        time={new Date(entry.created*1000).toLocaleString(lang)}
        datetime={new Date(entry.created*1000).toISOString()}/></li>
    {/each}
  </ul>
{:else if !busy && !error}<p class="folder-empty">{t("emptyFolder")}</p>{/if}
{#if error}<DesignMessage error text={t(error)}/>
{:else if !busy && page.next !== null}<MailLoadMore label={t("loading")} load={() => void load(true)}/>{/if}

{#if selected}
  {@const entry = selected}
  <BottomSheet centered bind:open={detailsOpen} label={t("queueDetails").replace("{recipient}", entry.recipient)} closeLabel={t("closeMenu")}>
    {#snippet header()}{entry.recipient}{/snippet}
    <dl>
      <dt>{t("queueSender")}</dt><dd>{entry.sender}</dd>
      <dt>{t("queueColumnStatus")}</dt><dd>{t("queueShort_" + entry.state)}</dd>
      <dt>{t("queueAcceptedAt")}</dt><dd>{new Date(entry.created * 1000).toLocaleString(lang)}</dd>
    </dl>
  </BottomSheet>
{/if}
