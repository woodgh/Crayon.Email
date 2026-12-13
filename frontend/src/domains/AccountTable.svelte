<script lang="ts">
  import { formatBytes } from "../services/format";
  import Button from "../design/DesignButton.svelte";
  import Dialog from "../design/DesignDialog.svelte";
  import ForwardDestination from "../mailbox/ForwardDestination.svelte";
  import type { Destination } from "../mailbox/ClientSettings.svelte";
  import { api, ApiError } from "../services/api";
  import Badge from "../design/DesignBadge.svelte";
  import DeletionButton from "./DeletionButton.svelte";
  import ActivationButton from "./ActivationButton.svelte";
  import type { Account } from "../services/domain-directory";

  let { accounts = $bindable(), lang, t, busy, act, refresh, onDisabled }: {
    accounts: Account[];
    lang: string;
    t: (key: string) => string;
    busy: boolean;
    refresh: () => Promise<void>;
    act: (fn: () => Promise<void>) => Promise<void>;
    onDisabled?: () => Promise<void>;
  } = $props();
  let dialog: Dialog;
  let target = $state<Account>();
  let destination = $state<Destination>();
  let forwardError = $state("");

  async function openForward(account: Account) {
    destination = await api<Destination>("mail/forward-destination?account=" + account.id);
    target = account;
    forwardError = "";
    dialog.open();
  }

  function updateForward(change: () => Promise<void>) {
    return act(async () => {
      forwardError = "";
      try { await change(); }
      catch (error) {
        forwardError = error instanceof ApiError ? error.code : "network";
        throw error;
      }
    });
  }
</script>

<div class="tables">
  {#each [false, true] as invited (invited)}
    {@const title = t(invited ? "invitedMail" : "createdMail")}
    <div class="frame">
      <table aria-label={title}>
        <thead><tr><th scope="col">{title}</th><th scope="col" class="storage">{t("limitsUsed")}</th><th scope="col"><span class="sr-only">{t("domainManage")}</span></th></tr></thead>
        <tbody>
          {#each accounts.filter(item => !!item.invited === invited) as account (account.id)}
            <tr class="AccountRow">
              <th scope="row">
                {account.address.split("@")[0]}
                {#if !account.active}<Badge tone="danger">{t("inactive")}</Badge>{/if}
              </th>
              <td class="storage">{formatBytes(account.used, lang)}</td>
              <td>
                <div class="tools" role="group" aria-label={account.address}>
                  {#if account.can_use_web_mail}
                    <Button icon="link" size="small" variant="plain" label={t("forwardDestination") + " · " + account.address}
                      disabled={busy} onclick={() => act(() => openForward(account))}/>
                  {/if}
                  <ActivationButton scope="accounts" id={account.id} name={account.address} bind:active={account.active} {t} {busy} {act} {onDisabled}/>
                  {#if account.can_reset_password}<DeletionButton scope="accounts" id={account.id} name={account.address} {busy} {act} {t} {refresh}/>{/if}
                </div>
              </td>
            </tr>
          {:else}
            <tr><td colspan="3" class="empty">{t(invited ? "emptyInvitedMail" : "emptyCreatedMail")}</td></tr>
          {/each}
        </tbody>
      </table>
    </div>
  {/each}
</div>

<Dialog compact bind:this={dialog} label={t("forwardDestination")} doneLabel={t("closeMenu")}>
  {#if target && destination}
    <strong>{target.address}</strong>
    <ForwardDestination account={target.id} bind:destination {busy} {t} act={updateForward}/>
    {#if forwardError}<p role="alert">{t(forwardError)}</p>{/if}
  {/if}
</Dialog>

<style>
  .tables {
    display: grid;
    gap: var(--space-lg);
    min-width: 0;
    padding: var(--space-lg);
    background: var(--color-surface);
    border-radius: var(--radius-lg);
  }
  @media (max-width: 600px) {
    .tables { padding: var(--space-sm); }
  }
  .frame {
    min-width: 0;
    overflow-x: auto;
    border: var(--size-border) solid var(--color-divider);
    border-radius: var(--radius-lg);
  }
  table { width: 100%; border-collapse: collapse; table-layout: fixed; }
  th, td { padding: var(--space-sm) var(--space-md); text-align: start; }
  thead { background: var(--color-surface); }
  tbody tr { border-top: var(--size-border) solid var(--color-divider); }
  thead th.storage { width: 26%; }
  thead th:last-child { width: min(52%, calc(var(--size-hit-touch) * 6)); text-align: end; }
  tbody th { overflow-wrap: anywhere; }
  .storage { text-align: end; white-space: nowrap; font-variant-numeric: tabular-nums; }
  .tools { display: flex; justify-content: end; white-space: nowrap; }
  .empty { padding-block: var(--space-xxl); color: var(--color-text-secondary); text-align: center; }
</style>
