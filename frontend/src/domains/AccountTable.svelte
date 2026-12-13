<script lang="ts">
  import Badge from "../design/DesignBadge.svelte";
  import DeletionButton from "./DeletionButton.svelte";
  import ActivationButton from "./ActivationButton.svelte";
  import type { Account } from "../services/domain-directory";

  let { accounts = $bindable(), t, busy, act, refresh, onDisabled }: {
    accounts: Account[];
    t: (key: string) => string;
    busy: boolean;
    refresh: () => Promise<void>;
    act: (fn: () => Promise<void>) => Promise<void>;
    onDisabled?: () => Promise<void>;
  } = $props();
</script>

<div class="frame">
  <table aria-label={t("accounts")}>
    <thead><tr><th scope="col">{t("accounts")}</th><th scope="col"><span class="sr-only">{t("domainManage")}</span></th></tr></thead>
    <tbody>
      {#each accounts as account, i (account.id)}
        <tr class="AccountRow">
          <th scope="row">
            {account.address}
            {#if !account.active}<Badge tone="danger">{t("inactive")}</Badge>{/if}
          </th>
          <td>
            <div class="tools" role="group" aria-label={account.address}>
              <ActivationButton scope="accounts" id={account.id} name={account.address} bind:active={accounts[i].active} {t} {busy} {act} {onDisabled}/>
              {#if account.can_reset_password}<DeletionButton scope="accounts" id={account.id} name={account.address} {busy} {act} {t} {refresh}/>{/if}
            </div>
          </td>
        </tr>
      {:else}
        <tr><td colspan="2" class="empty">{t("emptyAccounts")}</td></tr>
      {/each}
    </tbody>
  </table>
</div>

<style>
  .frame {
    min-width: 0;
    overflow-x: auto;
    border: var(--size-border) solid var(--color-divider);
    border-radius: var(--radius-lg);
  }
  table { width: 100%; border-collapse: collapse; }
  th, td { padding: var(--space-sm) var(--space-md); text-align: start; }
  thead { background: var(--color-surface); }
  tbody tr { border-top: var(--size-border) solid var(--color-divider); }
  thead th:last-child { text-align: end; }
  tbody th { overflow-wrap: anywhere; }
  td:not(.empty) { width: 1%; }
  .tools { display: flex; justify-content: end; white-space: nowrap; }
  .empty { color: var(--color-text-secondary); text-align: center; }
</style>
