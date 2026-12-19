<script module lang="ts">
  /** 관리자 메일함 폴더. 바깥 메뉴(사이드바)가 이 순서로 보여 준다. */
  export const adminFolders = [
    {id:"Inbox",icon:"mailbox"}, {id:"Outbox",icon:"clock"}, {id:"Sent",icon:"send"},
    {id:"Spam",icon:"security"}, {id:"Trash",icon:"trash"}
  ] as const;
</script>

<script lang="ts">
  import DesignMessage from "../design/DesignMessage.svelte";
  let labelEditor = $state<MessageLabels>();
  import Dropdown from "../design/DesignDropdownButton.svelte";
  import Icon from "../design/DesignIcon.svelte";
  import { matchesLabel, readLabels } from "./mail-labels";
  import SpamAction from "./SpamAction.svelte";
  import MessageLabels from "./MessageLabels.svelte";
  import SenderSearch from "./SenderSearch.svelte";
  import MailHeading from "./MailHeading.svelte";
  import "./outlook.css";
  import MailReaderLoading from "./MailReaderLoading.svelte";
  import { pullToRefresh } from "./pullToRefresh";
  import MailSplit from "./MailSplit.svelte";
  import PageTitle from "../design/Widgets/PageTitle.svelte";
  import {onMount} from "svelte";
  import {api, ApiError, type Page} from "../services/api";
  import type {Domain} from "../services/domain-directory";
  import MailLoadMore from "./MailLoadMore.svelte";
  import { groupMailByDay } from "./mailDays";
  import MailDateDivider from "./MailDateDivider.svelte";
  import MailRecipients from "./MailRecipients.svelte";
  import MailRow from "../design/Widgets/MailRow.svelte";
  import { formatBytes } from "../services/format";
  import Button from "../design/DesignButton.svelte";
  let {login,activeLabel,t,lang,initial,initialDomain="",view=$bindable()}:{login:string;activeLabel:string;t:(key:string)=>string;lang:string;
    /** 처음 열 때 거를 도메인 id(빈 값은 전체). */
    initialDomain?:string;
    /** 처음 열 때 보일 화면: "compose"(새 메일) 또는 폴더 이름. */
    initial?:string;
    /** 지금 보이는 화면("compose" 또는 폴더 이름). 바깥 메뉴의 현재 표시에 쓴다. */
    view?:string}=$props();
  import Outbox, { type Delivery } from "./Outbox.svelte";
  import AdminComposer from "./AdminComposer.svelte";
  let reply=$state<{from:string;to:string;subject:string;quote:string}|null>(null);
  let delivery = $state<Delivery | null>(null);
  let composer=$state<ReturnType<typeof AdminComposer>>();
  let outbox=$state<ReturnType<typeof Outbox>>();
  export function canLeave(){return composer?.canLeave()??true}
  function leaveComposer(){
    if(!canLeave())return false;
    composing=false;
    return true;
  }
  function startCompose(){
    submitted=false;composing=true;
  }
  function quotedText(preview:Preview){
    if(preview.text)return preview.text;
    const parsed=document.createElement("template");
    parsed.innerHTML=preview.html??"";
    for(const node of parsed.content.querySelectorAll("br,p,div,li,tr,blockquote,h1,h2,h3,h4,h5,h6"))node.after("\n");
    return parsed.content.textContent?.trim()??"";
  }
  let composing=$state(false), submitted=$state(false);
  import BodyFrame from "./MailBodyFrame.svelte";
  type Entry={uid:number;mailbox:number;address:string;date:number;bytes:number;subject?:string|null;from_name?:string|null;from_address?:string|null};
  /** 목록·읽기 창에 쓸 보낸 사람(받은 쪽 폴더) 또는 메일 계정 주소. */
  function sender(entry:Entry){return entry.from_name??entry.from_address??entry.address;}
  /** 오늘 메일은 시각만, 그 전은 날짜만 짧게 쓴다. */
  function shortTime(seconds:number){const date=new Date(seconds*1000);return date.toDateString()===new Date().toDateString()?date.toLocaleTimeString(lang,{hour:"numeric",minute:"2-digit"}):date.toLocaleDateString(lang,{month:"short",day:"numeric"});}
  let domains=$state<Domain[]>([]), domain=$state(""), folder=$state("Inbox"), offset=$state(0);
  let busy=$state(true), error=$state(""), more=$state(false), entries=$state<Entry[]>([]);
  type Preview={recipients?: {to:string[];cc:string[]};text:string|null;html:string|null};
  let selected=$state<Entry|null>(null), body=$state<Preview|null>(null);
  let readError=$state("");
  function selectEntry(entry:Entry|null){
    delivery=null;selected=entry;body=null;readError="";bodyBusy=false;
  }
  let bodyBusy=$state(false);
  async function openBody(){
    if(!selected)return;
    const target=selected;
    bodyBusy=true;readError="";
    try{
      const result=await api<Preview>("admin/mailbox/"+target.mailbox+"/"+target.uid+"/preview");
      if(selected?.mailbox===target.mailbox && selected?.uid===target.uid)body=result;
    }catch(e){
      if(selected?.mailbox===target.mailbox && selected?.uid===target.uid)readError=e instanceof ApiError?e.code:"network";
    }finally{if(selected === target)bodyBusy=false}
  }
  let senderSearchOpen = $state(false);
  let senderQuery = $state("");
  let senderFilter = "";
  function applySender(value: string) {
    const next = value.trim().toLowerCase();
    if (next === senderFilter) return;
    senderFilter = next;
    void load();
  }
  async function loadSenders(offset: number) {
    const query = new URLSearchParams({folder, offset: String(offset)});
    if (domain) query.set("domain", domain);
    const page = await api<{items: Entry[]; more: boolean}>("admin/mailbox?" + query);
    return {
      items: page.items.filter(entry => matchesLabel(login, entry.mailbox, entry.uid, activeLabel)),
      next: page.more && page.items.length ? offset + page.items.length : null
    };
  }
  function toggleSenderSearch() {
    senderSearchOpen = !senderSearchOpen;
    if (!senderSearchOpen) {
      senderQuery = "";
      applySender("");
    }
  }
  let pendingMatches: Entry[] = [];
  let sourceMore = true;
  let appending = $state(false);
  async function messageAction(action:"delete"|"reply"|"forward"|"restore"|"classification"){
    if(!selected || busy)return;
    const permanent=folder==="Trash";
    if(action==="delete" && permanent && !window.confirm(t("confirmPermanentDelete")))return;
    busy=true;readError="";
    const path="admin/mailbox/"+selected.mailbox+"/"+selected.uid;
    try{
      if(action==="reply" || action==="forward"){
        const message = selected;
        const subject = message.subject || t("noSubject");
        const target = action === "reply"
          ? await api<{to:string[];subject:string}>(path+"/reply-target")
          : {to: [], subject: /^fwd:/i.test(subject) ? subject : "Fwd: " + subject};
        const preview=body??await api<Preview>(path+"/preview");
        const quote = quotedText(preview);
        reply={from:message.address,to:target.to.join(", "),subject:target.subject,
          quote:action === "forward" ? [message.from_address || sender(message), new Date(message.date*1000).toLocaleString(lang), "", quote].join("\n") : quote};
        startCompose();
      }else{
        if(action==="restore")await api(path+"/restore","POST",{});
        else if(action==="classification")await api(path+"/classification","POST",{spam:folder!=="Spam"});
        else await api(path+"/remove","POST",{permanent});
        await load();
      }
    }catch(e){readError=e instanceof ApiError?e.code:"network"}
    finally{busy=false}
  }
  let domainsLoaded=$state(false);
  let loadVersion = 0;
  function refreshList() {
    if (!busy && !appending) return folder === "Outbox" ? outbox?.reload() : load();
  }
  function load(){ return readPage(false); }
  async function readPage(append: boolean){
    if (append && (appending || busy || !more)) return;
    const version = append ? loadVersion : ++loadVersion;
    if (append) appending = true;
    else {
      selectEntry(null); busy=true; entries=[]; offset=0; more=false;
      sourceMore=true; pendingMatches=[]; appending=false;
    }
    error="";
    try {
      if(!domainsLoaded){
        let after:number|null=null;
        const list:Domain[]=[];
        do {
          const page:Page<Domain>=await api("domains"+(after===null?"":"?after="+after));
          list.push(...page.items);after=page.next;
        } while(after!==null);
        if(version !== loadVersion)return;
        domains=list;domainsLoaded=true;
      }
      if(folder==="Outbox")return;
      const query=new URLSearchParams({folder,offset:String(offset)});
      if(domain)query.set("domain",domain);
      while (pendingMatches.length < 10 && sourceMore) {
        query.set("offset", String(offset));
        const page = await api<{items:Entry[];more:boolean}>("admin/mailbox?"+query);
        if (version !== loadVersion) return;
        offset += page.items.length;
        sourceMore = page.more && page.items.length > 0;
        pendingMatches.push(...page.items.filter(item => matchesLabel(login,item.mailbox,item.uid,activeLabel) &&
          (!senderFilter || [item.from_name, item.from_address].some(value => value?.toLowerCase().includes(senderFilter)))));
      }
      const batch = pendingMatches.splice(0, 10);
      const existing = new Set(entries.map(entry => entry.mailbox + ":" + entry.uid));
      entries = [...entries, ...batch.filter(entry => !existing.has(entry.mailbox + ":" + entry.uid))];
      more = sourceMore || pendingMatches.length > 0;
    } catch(e){if(version === loadVersion)error=e instanceof ApiError?e.code:"network"}
    finally{if(version === loadVersion){busy=false;appending=false}}
  }
  /** 바깥(사이드바)에서 새 메일 또는 폴더를 연다. 쓰던 메일이 있으면 확인을 거친다. */
  export function open(name:string){
    if(name==="compose"){if(composing)return;selectEntry(null);reply=null;startCompose();return}
    if(!leaveComposer())return;
    folder=name;offset=0;void load();
  }
  /** 바깥(사이드바 도메인 선택)에서 거를 도메인을 바꾼다. 쓰던 메일이 있으면 확인을 거친다. 바꿨으면 true. */
  export function filter(value:string){
    if(value===domain)return true;
    if(!leaveComposer())return false;
    domain=value;offset=0;void load();
    return true;
  }
  $effect(()=>{view=composing?"compose":folder});
  onMount(()=>{
    domain=initialDomain;
    if(initial==="compose")startCompose();
    else if(initial)folder=initial;
    void load();
  });
</script>
<div class="stack mailbox-page">
  <PageTitle title={t("mailbox")}/>
  {#if submitted}<DesignMessage text={t("mailSubmitted")}/>{/if}
  {#if composing && !domainsLoaded}
    {#if error}<DesignMessage error text={t(error)}/><Button onclick={load}>{t("retry")}</Button>
    {:else}<p role="status">{t("loading")}</p>{/if}
  {:else if composing}
    <AdminComposer bind:this={composer} {reply} {domains} scope={domain} {t} close={sent=>{composing=false;submitted=sent;if(sent){folder="Sent";offset=0;void load()}}}/>
  {:else}
    <!-- 모든 폴더(받은·보낼·보낸·스팸·휴지통)가 같은 아웃룩 2단 분할 스타일을 쓴다. -->
    <MailSplit selected={!!selected || !!delivery} label={t("folder"+folder)}>
      {#snippet messageList()}
      <section use:pullToRefresh={refreshList} class="list-pane" aria-live="polite" aria-label={t("folder"+folder)}>
        <div class="list-head">
          <MailHeading icon={adminFolders.find(item => item.id === folder)?.icon ?? "mailbox"} title={readLabels(login).find(label => label.id === activeLabel)?.name || t("folder"+folder)}>
          <div class="heading-actions">
            {#if senderSearchOpen && folder !== "Outbox"}
              {#key JSON.stringify([login, domain, folder, activeLabel])}
                <SenderSearch label={t("searchSender")} bind:value={senderQuery} apply={applySender} load={loadSenders}/>
              {/key}
            {/if}
            {#if folder !== "Outbox"}<Button variant="plain" size="small" icon="search" label={t("searchSender")} expanded={senderSearchOpen} onclick={toggleSenderSearch}/>{/if}
          <Button variant="plain" size="small" icon="refresh" label={t("refreshMail")} disabled={busy || appending}
            onclick={refreshList}/>
          </div>
          </MailHeading>
        </div>
        {#if folder==="Outbox"}
          {#key domain}<Outbox bind:selected={delivery} bind:this={outbox} {domain} {lang} {t}/>{/key}
        {:else if busy}
          <p class="folder-empty">{t("loading")}</p>
        {:else if error}
          <div class="pane-error"><DesignMessage error text={t(error)}/><Button onclick={load}>{t("retry")}</Button></div>
        {:else}
          {#if !entries.length}<p class="folder-empty">{t("emptyFolder")}</p>
          {:else}{#each groupMailByDay(entries, entry => entry.date) as group}
            <ul class="messages">
              <MailDateDivider date={group.date} {lang}/>
            {#each group.items as entry (entry.mailbox+"-"+entry.uid)}
              {@const active = selected?.mailbox === entry.mailbox && selected?.uid === entry.uid}
              <li class:selected={active}><MailRow icon={folder==="Sent" ? "send" : folder==="Trash" ? "trash" : folder==="Spam" ? "security" : "mailbox"}
                avatar={sender(entry)} primary={sender(entry)} secondary={entry.subject || t("noSubject")}
                time={shortTime(entry.date)} datetime={new Date(entry.date*1000).toISOString()}
                onclick={()=>{selectEntry(entry);void openBody()}}>
                  <MessageLabels {login} {t} mailbox={entry.mailbox} uid={entry.uid}/>
                </MailRow>
                </li>
            {/each}
          </ul>
            {/each}{/if}
          {#if more && !appending}<MailLoadMore label={t("loading")} load={() => void readPage(true)}/>{/if}
        {/if}
      </section>
      {/snippet}
      {#snippet reader()}
      <section class="reading-pane" aria-label={t("message")}>
        {#if folder === "Outbox" && delivery}
          <div class="reader-tools">
            <span class="mobile-back"><Button size="small" variant="plain" icon="chevronLeft" label={t("back")} onclick={()=>delivery=null}/></span>
          </div>
          <header class="reader-head">
            <h2 class="subject">{delivery.recipient}</h2>
            <strong>{t("queueSender")} · {delivery.sender}</strong>
            <div class="reader-meta">
              <span>{t("queueShort_" + delivery.state)}</span><span>·</span>
              <time datetime={new Date(delivery.created*1000).toISOString()}>{new Date(delivery.created*1000).toLocaleString(lang)}</time>
            </div>
          </header>
        {:else if selected}
          <div class="reader-tools" role="toolbar" aria-label={t("message")}>
            <span class="mobile-back"><Button size="small" variant="plain" icon="chevronLeft" label={t("back")} disabled={busy} onclick={()=>selectEntry(null)}/></span>
            <MessageLabels {login} {t} mailbox={selected.mailbox} uid={selected.uid} bind:this={labelEditor} editable/>
            <div class="reader-actions">
              {#if folder==="Trash"}<Button size="small" variant="plain" icon="refresh" iconOnCompact showDesktopIcon label={t("restoreMail")} disabled={busy||bodyBusy} onclick={()=>messageAction("restore")}>{t("restoreMail")}</Button>
              {:else}<Button size="small" variant="plain" icon="reply" iconOnCompact showDesktopIcon label={t("replyMail")} disabled={busy||bodyBusy} onclick={()=>messageAction("reply")}>{t("replyMail")}</Button>{/if}
              <Button size="small" variant="plain" icon="forward" iconOnCompact showDesktopIcon label={t("forwardText")} disabled={busy || bodyBusy || !body} onclick={()=>messageAction("forward")}>{t("forwardText")}</Button>
              {#if folder === "Spam"}
                <Button size="small" variant="plain" icon="security" iconOnCompact showDesktopIcon label={t("notSpam")} disabled={busy || bodyBusy} onclick={()=>messageAction("classification")}>{t("notSpam")}</Button>
              {:else}
                {#key "admin/mailbox/" + selected.mailbox + "/" + selected.uid}<SpamAction {t} path={"admin/mailbox/" + selected.mailbox + "/" + selected.uid} sender={selected.from_address} subject={selected.subject} disabled={busy || bodyBusy} changed={load}/>{/key}
              {/if}
              <Button size="small" variant="plain" icon="trash" iconOnCompact showDesktopIcon label={t("mailDelete")} destructive disabled={busy||bodyBusy} onclick={()=>messageAction("delete")}>{t("mailDelete")}</Button>
            </div>
            <Dropdown size="small" variant="quiet" label={t("moreMenu")} selected=""
              options={[{ value: "labels", name: t("assignMailLabels"), icon: "tag" }]} change={() => labelEditor?.open()}>
              {#snippet triggerContent()}<Icon name="more"/>{/snippet}
            </Dropdown>
          </div>
          <header class="reader-head">
            <h2 class="subject">{selected.subject || t("noSubject")}</h2>
            <strong>{selected.from_name ? `${selected.from_name} <${selected.from_address ?? ""}>` : (selected.from_address ?? t("unknownSender"))}</strong>
            <MailRecipients recipients={body?.recipients} {t}/>
            <div class="reader-meta">
              <time datetime={new Date(selected.date*1000).toISOString()}>{new Date(selected.date*1000).toLocaleString(lang)}</time>
              <span>·</span>
              <span>{formatBytes(selected.bytes, lang)}</span>
            </div>
          </header>
          {#if body && readError}<DesignMessage error text={t(readError)}/>{/if}
          {#if body}
            <div class="reader-body">
              {#if body.html}<BodyFrame title={t("message")} html={body.html}/>
              {:else}<pre>{body.text || t("mailBodyEmpty")}</pre>{/if}
            </div>
          {:else if bodyBusy}
            <MailReaderLoading label={t("loading")}/>
          {:else}
            <div class="pane-error"><DesignMessage error text={t(readError)}/><Button onclick={openBody}>{t("retry")}</Button></div>
          {/if}
        {/if}
      </section>
      {/snippet}
    </MailSplit>
  {/if}
</div>
<style>
  .heading-actions { display: flex; align-items: center; min-width: 0; }
  @media (max-width: 600px) {
    .heading-actions:has(:global(.sender-search)) { flex: 1; }
  }
  .heading-actions > :global(button) { flex-shrink: 0; }
  pre { white-space: pre-wrap; overflow-wrap: anywhere; font: inherit; margin: 0; }
</style>
