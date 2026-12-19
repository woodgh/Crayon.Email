<script module lang="ts">
  import {api,type Page} from "../services/api";
  import type {AuditEvent} from "../design/Widgets/AuditEvents.svelte";
  export type AuditPage = Page<AuditEvent>;
  export function readAudit(after = 0, action = "", query = "") {
    return api<AuditPage>("account/audit/search?limit=10&after=" + after, "POST", {query, action});
  }
</script>
<script lang="ts">
  import { apiUrl } from "../services/cloudAuth";
  import {untrack} from "svelte";
  import Card from "../design/DesignCard.svelte";
  import PageTitle from "../design/Widgets/PageTitle.svelte";
  import AuditEvents from "../design/Widgets/AuditEvents.svelte";
  import Button from "../design/DesignButton.svelte";
  import DomainDropdown from "../domains/DomainDropdown.svelte";
  import Dropdown from "../design/DesignDropdownButton.svelte";

  let {initial, domains = [], lang, t, busy, act}: {
    initial: AuditPage; domains?: {id: number; name: string}[]; lang: string; t: (key:string)=>string; busy: boolean;
    act: (action:()=>Promise<void>)=>Promise<void>;
  } = $props();
  const actions = ["domain_created","domain_limits_changed","domain_deleted","domain_enabled","domain_disabled","account_created","signup_opened","signup_closed","tenant_created","sso_provider_added","sso_provider_removed","account_limits_changed","account_deleted","account_enabled",
    "account_disabled","password_reset","admin_granted","admin_revoked","queue_policy_changed","content_threshold_changed","domain_content_threshold_changed","server_sender_spam","server_sender_inbox","server_sender_removed","domain_sender_spam","domain_sender_inbox","domain_sender_removed","delivery_retry_requested","delivery_cancelled","relay_test_requested","backup_schedule_changed","backup_requested","encrypted_backup_prepared","certificate_enrollment_requested","backup_verification_requested","backup_restore_requested"];
  let domainOptions = $derived([{value:"",name:t("allDomains")},...domains.map(d=>({value:d.name,name:d.name}))]);
  let options = $derived([{value:"",name:t("auditAll")},...actions.map(value=>({value,name:t("audit_"+value)}))]);
  let page = $state(untrack(()=>initial));
  let cursors = $state([0]), domain = $state(""), action = $state("");
  let appliedDomain = $state(""), appliedAction = $state("");

  async function load(history: number[], nextAction = appliedAction, nextDomain = appliedDomain) {
    const result = await readAudit(history[history.length-1], nextAction, nextDomain);
    page = result;
    cursors = history;
    appliedAction = nextAction;
    appliedDomain = nextDomain;
  }
</script>
<div class="page">
  <PageTitle title={t("auditLog")}/>
  <Card borderless transparent>
    <form class="audit-filter" onsubmit={(event)=>{event.preventDefault();act(()=>load([0],action,domain));}}>
      <DomainDropdown options={domainOptions} selected={domain} label={t("domainScope")} change={value=>domain=value} disabled={busy}/>
      <Dropdown {options} selected={action} label={t("auditAction")} change={value=>action=value} disabled={busy}/>
      <Button type="submit" icon="search" label={t("searchMail")} disabled={busy}/>
      <Button variant="secondary" icon="download" label={t("auditExport")} disabled={busy} onclick={()=>window.location.assign(apiUrl("account/audit/export"))}/>
    </form>
    <AuditEvents events={page.items} {lang} {t}/>
    {#if !page.items.length}<p>{t("auditEmpty")}</p>{/if}
    {#if cursors.length>1 || page.next!==null}
      <div class="pagination">
        <Button variant="secondary" size="small" icon="chevronLeft" label={t("queuePrevious")} disabled={busy || cursors.length===1} onclick={()=>act(()=>load(cursors.slice(0,-1)))}/>
        <span aria-live="polite">{cursors.length.toLocaleString(lang)}</span>
        <Button variant="secondary" size="small" icon="chevronRight" label={t("queueNext")} disabled={busy || page.next===null} onclick={()=>act(()=>load([...cursors,page.next!]))}/>
      </div>
    {/if}
  </Card>
</div>

<style>
  .pagination {
    display: flex;
    justify-content: center;
    align-items: center;
    gap: var(--space-sm);
  }
  .audit-filter {
    grid-template-columns: minmax(0, 1fr) minmax(0, 1fr) auto auto;
    align-items: center;
    gap: var(--space-sm);
  }
  .audit-filter > :global(.DesignDropdownButton) {
    min-width: 0;
  }
  @media (max-width: 600px) {
    .audit-filter {
      grid-template-columns: minmax(0, 1fr) auto auto;
    }
    .audit-filter > :global(.DesignDropdownButton:first-child) {
      grid-column: 1 / -1;
    }
  }
</style>
