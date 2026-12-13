<script lang="ts">
  import { untrack } from "svelte";
  import { api } from "../services/api";
  import { readAccounts, type Account, type DomainSummary, type Page } from "../services/domain-directory";
  import Button from "../design/DesignButton.svelte";
  import Field from "../design/DesignTextField.svelte";
  import Password from "../design/DesignPasswordField.svelte";
  import AccountTable from "./AccountTable.svelte";
  let { domain, initial, t, lang, busy, act, onDisabled, changed }: {
    domain: DomainSummary; initial: Page<Account>; t: (key:string)=>string; lang:string; busy:boolean;
    act: (fn:()=>Promise<void>)=>Promise<void>; onDisabled:()=>Promise<void>; changed:()=>Promise<void>;
  } = $props();
  let page = $state(untrack(()=>initial));
  let local = $state(""), password = $state("");
  async function refresh() {
    page = await readAccounts(domain.id);
    await changed();
  }
  async function create() {
    await api("domains/"+domain.id+"/accounts","POST",{local,password});
    password = ""; local = "";
    await refresh();
  }
  async function more() {
    const result = await readAccounts(domain.id,page.next);
    page = {items:[...page.items,...result.items],next:result.next};
  }
</script>
<div class="account-section">
  <header><h2>{t("accounts")}</h2><span class="count">{domain.account_count.toLocaleString(lang)}</span></header>
  {#if !domain.active}<p>{t("domainAccountsDisabled")}</p>
  {/if}
  <AccountTable {lang} bind:accounts={page.items} {t} {busy} {act} {refresh} {onDisabled}/>
  {#if page.next !== null}<Button variant="secondary" disabled={busy} onclick={()=>act(more)}>{t("loadMore")}</Button>{/if}
  <form class="create" onsubmit={event=>{event.preventDefault(); void act(create);}}>
    <h3>{t("accountStep")}</h3>
    <div class="fields">
    <Field label={t("localPart")} suffixText={"@" + domain.name} bind:value={local} disabled={busy}/>
    <Password label={t("password")} show={t("showPassword")} hide={t("hidePassword")} bind:value={password} autocomplete="new-password" disabled={busy}/>
    </div>
    <div class="submit"><Button type="submit" disabled={busy}>{t("accountStep")}</Button></div>
  </form>
</div>

<style>
  .account-section, .create, .fields {
    display: grid;
    gap: var(--space-lg);
    min-width: 0;
  }
  header {
    display: flex;
    align-items: center;
    gap: var(--space-sm);
  }
  h2, h3 { margin: 0; }
  h3 { font-size: var(--text-callout-size); }
  .count {
    padding: 0 var(--space-sm);
    border-radius: var(--radius-full);
    color: var(--color-primary);
    background: var(--color-surface);
    font-variant-numeric: tabular-nums;
  }
  .create {
    padding-top: var(--space-xl);
    border-top: var(--size-border) solid var(--color-divider);
  }
  .fields {
    grid-template-columns: repeat(auto-fit, minmax(min(100%, calc(var(--space-xxxl) * 4)), 1fr));
  }
  .submit { display: grid; }
  @media (min-width: 600px) {
    .submit { justify-content: end; }
  }
</style>
