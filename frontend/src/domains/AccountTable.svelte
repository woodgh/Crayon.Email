<script lang="ts">
  import { formatBytes } from "../services/format";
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

<style>
  .tables { display: grid; gap: var(--space-lg); min-width: 0; }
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
  thead th:last-child { width: min(36%, calc(var(--size-hit-touch) * 5)); text-align: end; }
  tbody th { overflow-wrap: anywhere; }
  .storage { text-align: end; white-space: nowrap; font-variant-numeric: tabular-nums; }
  .tools { display: flex; justify-content: end; white-space: nowrap; }
  .empty { padding-block: var(--space-xxl); color: var(--color-text-secondary); text-align: center; }
</style>
