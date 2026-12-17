<script lang="ts">
  import RecipientField from "./RecipientField.svelte";
  import DesignMessage from "../design/DesignMessage.svelte";
  import MailHeading from "./MailHeading.svelte";
  import {onMount} from "svelte";
  import {api,ApiError} from "../services/api";
  import {readAccounts,type Account,type Domain} from "../services/domain-directory";
  import Button from "../design/DesignButton.svelte";
  import Field from "../design/DesignTextField.svelte";
  import Dropdown from "../design/DesignDropdownButton.svelte";
  import Editor from "../design/DesignDocumentEditor.svelte";
  let {domains,scope,t,close,reply}:{reply:{from:string;to:string;subject:string;quote:string}|null;domains:Domain[];scope:string;t:(key:string)=>string;close:(sent:boolean)=>void}=$props();
  let accounts=$state<Account[]>([]), account=$state("");
  let to=$state(""),cc=$state(""),bcc=$state(""),subject=$state(""),markdown=$state(""),html=$state("");
  let busy=$state(false),error=$state("");
  const active=$derived(domains.filter(d=>d.active && (!scope || String(d.id)===scope)));
  function report(e:unknown){error=e instanceof ApiError?e.code:"network"}
  // 보낸 사람 목록은 보이는 모든 활성 도메인의 활성 계정을 도메인 순서대로 모은다.
  async function loadSenders(preferred?:string){
    busy=true;
    try{
      const list:Account[]=[];
      for(const d of active){
        let cursor:number|null=null;
        do{
          const page=await readAccounts(d.id,cursor);
          list.push(...page.items.filter(a=>a.active && a.can_use_web_mail));cursor=page.next;
        }while(cursor!==null);
      }
      accounts=list;const sender=(preferred&&list.find(a=>a.address===preferred))||list[0];account=sender?String(sender.id):"";
    }catch(e){report(e)}finally{busy=false}
  }
  onMount(()=>{
    to=reply?.to??"";subject=reply?.subject??"";
    void loadSenders(reply?.from);
  });
  async function uploadImage(file:File):Promise<string>{
    const res=await api<{url:string}>("mail/images","POST",file);
    return res.url;
  }
  async function send(){
    if(busy||!account)return;
    busy=true;error="";
    try{await api("admin/mailbox/compose","POST",{account:Number(account),to,cc,bcc,subject,markdown,html});close(true)}
    catch(e){report(e)}finally{busy=false}
  }
  export function canLeave(){return !busy && (!(to||cc||bcc||subject||markdown.trim()) || window.confirm(t("dropEdits")))}
  function cancel(){if(canLeave())close(false)}
</script>
<form class="document" onsubmit={e=>{e.preventDefault();void send()}}>
  <div class="list-head compose-heading">
    <MailHeading icon="compose" title={t("newMail")}>
      <div class="actions">
        <Button type="submit" icon="send" disabled={busy||!account||!(to.trim()||cc.trim()||bcc.trim())}>{t("sendMail")}</Button>
        <Button variant="plain" disabled={busy} onclick={cancel}>{t("cancelEdit")}</Button>
      </div>
    </MailHeading>
  </div>
  <div class="sender"><span>{t("fromMail")}</span>
    {#if accounts.length}<Dropdown variant="quiet" label={t("fromMail")} options={accounts.map(a=>({value:String(a.id),name:a.address}))} selected={account} change={v=>account=v} disabled={busy}/>
    {:else}<span>{t(busy?"loading":"sendersUnavailable")}</span>{/if}
  </div>
  <div class="recipient"><span aria-hidden="true">{t("toMail")}</span><RecipientField {t} label={t("toMail")} bind:value={to} disabled={busy}/></div>
  <div class="recipient"><span aria-hidden="true">{t("ccMail")}</span><RecipientField {t} label={t("ccMail")} bind:value={cc} disabled={busy}/></div>
  <div class="recipient"><span aria-hidden="true">{t("bccMail")}</span><RecipientField {t} label={t("bccMail")} bind:value={bcc} disabled={busy}/></div>
  <div class="subject"><Field label={t("subjectMail")} placeholder={t("subjectMail")} hideLabel bind:value={subject} required={false} disabled={busy}/></div>
  <Editor initialQuote={reply?.quote} {t} bind:text={markdown} bind:html {uploadImage} disabled={busy}/>
  {#if error}<DesignMessage error text={t(error)}/>{/if}
</form>
<style>
  .document{display:grid;gap:var(--space-md);min-width:0;padding:var(--space-xl);border-radius:var(--radius-lg);background:transparent}
  .sender,.recipient{display:grid;grid-template-columns:calc(var(--space-lg)*5) minmax(0,1fr);align-items:center;gap:var(--space-sm);border-bottom:var(--size-border) solid var(--color-divider);min-height:var(--size-hit-touch)}
  .sender>span,.recipient>span{color:var(--color-text-secondary)}
  .sender :global(.DesignDropdownButton){justify-self:start;max-width:100%}
  .recipient :global(.control),.subject :global(.control){border-color:transparent;background:transparent}
  .subject :global(input){font-size:var(--text-display-size);font-weight:var(--text-display-weight)}
  .actions{display:flex;align-items:center;gap:var(--space-sm);margin-inline-start:auto}
  @media(max-width:600px){.document{padding:var(--space-md)}}
</style>
