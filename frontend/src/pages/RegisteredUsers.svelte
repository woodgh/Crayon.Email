<script lang="ts">
  import Card from "../design/DesignCard.svelte";
  import Table from "../design/DesignTable.svelte";
  import Badge from "../design/DesignBadge.svelte";
  import Button from "../design/DesignButton.svelte";
  import Dialog from "../design/DesignDialog.svelte";
  import { api, ApiError } from "../services/api";

  type User = { id: number; login: string; email: string | null; enabled: boolean };
  let { t }: { t: (key: string) => string } = $props();
  const load = () => api<User[]>("system/users/details");
  let users = $state(load());
  let dialog: Dialog;
  let target = $state<User | null>(null);
  let removing = $state(false), busy = $state(false), error = $state("");
  const action = $derived(removing ? "actionDelete" : target?.enabled ? "actionDisable" : "actionEnable");
  function confirm(user: User, remove: boolean) {
    target = user;
    removing = remove;
    error = "";
    dialog.open();
  }
  async function apply() {
    if (!target || busy) return;
    busy = true;
    try {
      const path = "system/users/" + target.id;
      if (removing) await api(path, "DELETE");
      else await api(path, "PUT", {enabled: !target.enabled});
      users = load();
      dialog.close();
    } catch (e) {
      error = e instanceof ApiError ? e.code : "network";
    } finally { busy = false; }
  }
</script>

<Card icon="accounts" title={t("users")}>
  {#await users}
    <p role="status">{t("loading")}</p>
  {:then rows}
    <Table>
      <table aria-label={t("users")}>
        <thead><tr>
          <th scope="col">{t("contactEmail")}</th>
          <th scope="col" class="subscription">{t("userSubscription")}</th><th scope="col"><span class="sr-only">{t("domainManage")}</span></th>
        </tr></thead>
        <tbody>
          {#each rows as user (user.id)}
            <tr>
              <th scope="row">{user.email ?? "—"} {#if !user.enabled}<Badge icon="pause">{t("inactive")}</Badge>{/if}</th>
              <td class="subscription"><Badge>{t("userSubscriptionUnknown")}</Badge></td>
              <td><div class="actions">
                <Button variant="plain" size="small" iconOnCompact showDesktopIcon icon={user.enabled ? "pause" : "play"}
                  label={user.login + " · " + t(user.enabled ? "actionDisable" : "actionEnable")} disabled={busy}
                  onclick={() => confirm(user, false)}>{t(user.enabled ? "actionDisable" : "actionEnable")}</Button>
                <Button variant="plain" size="small" destructive iconOnCompact showDesktopIcon icon="trash"
                  label={user.login + " · " + t("actionDelete")} disabled={busy} onclick={() => confirm(user, true)}>{t("actionDelete")}</Button>
              </div></td>
            </tr>
          {:else}
            <tr><td colspan="3" class="empty">{t("usersEmpty")}</td></tr>
          {/each}
        </tbody>
      </table>
    </Table>
  {:catch}
    <p role="alert">{t("usersLoadError")}</p>
    <Button onclick={() => users = load()}>{t("retry")}</Button>
  {/await}
</Card>
<Dialog bind:this={dialog} compact headingIcon={removing ? "trash" : "accounts"} label={t(action)} doneLabel={t("closeMenu")}>
  {#if target}
    <p>{t(removing ? "userDeletePrompt" : target.enabled ? "userDisablePrompt" : "userEnablePrompt").replace("{name}", () => target!.login)}</p>
    {#if error}<p role="alert">{t(error)}</p>{/if}
    <div class="actions"><Button disabled={busy} onclick={() => dialog.close()}>{t("cancelEdit")}</Button>
      <Button variant={removing ? "danger" : "primary"} disabled={busy} onclick={apply}>{t(action)}</Button></div>
  {/if}
</Dialog>

<style>
  th, td { padding: var(--space-sm) var(--space-md); }
  table .subscription { text-align: center; }
  .actions { display: flex; justify-content: flex-end; gap: var(--space-xs); }
  .empty { text-align: center; padding: var(--space-lg); color: var(--color-text-secondary); }
</style>
