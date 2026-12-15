<script lang="ts">
  import DesignMessage from "../design/DesignMessage.svelte";
  import Card from "../design/DesignCard.svelte";
  import Pagination from "../design/Widgets/Pagination.svelte";
  import Field from "../design/DesignTextField.svelte";
  import Table from "../design/DesignTable.svelte";
  import Badge from "../design/DesignBadge.svelte";
  import Button from "../design/DesignButton.svelte";
  import Dialog from "../design/DesignDialog.svelte";
  import { api, ApiError } from "../services/api";

  type User = { id: number; login: string; email: string | null; enabled: boolean };
  let { t, lang }: { lang: string; t: (key: string) => string } = $props();
  const load = () => api<User[]>("system/users/details");
  const pageSize = 10;
  let requestedPage = $state(1);
  let query = $state("");
  const search = $derived(query.trim().toLowerCase());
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
  <Field type="search" label={t("contactSearch")} placeholder={t("contactSearch")} hideLabel required={false} bind:value={() => query, value => { query = value; requestedPage = 1; }}/>
  {#await users}
    <p role="status">{t("loading")}</p>
  {:then rows}
    {@const matches = rows.filter(user => !search || [user.login, user.email].some(value => value?.toLowerCase().includes(search)))}
    {@const pages = Math.ceil(matches.length / pageSize)}
    {@const page = Math.min(requestedPage, Math.max(1, pages))}
    <div class="users-list"><Table>
      <table aria-label={t("users")}>
        <thead><tr>
          <th scope="col">{t("contactEmail")}</th>
          <th scope="col" class="subscription">{t("userSubscription")}</th><th scope="col"><span class="sr-only">{t("domainManage")}</span></th>
        </tr></thead>
        <tbody>
          {#each matches.slice((page - 1) * pageSize, page * pageSize) as user (user.id)}
            <tr>
              <th scope="row"><span class="desktop-email">{user.email ?? "—"}</span><span class="mobile-login">{user.login}</span> {#if !user.enabled}<Badge icon="pause">{t("inactive")}</Badge>{/if}</th>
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
            <tr><td colspan="3" class="empty">{t(rows.length && search ? "contactNoResults" : "usersEmpty")}</td></tr>
          {/each}
        </tbody>
      </table>
    </Table></div>
    {#if pages > 1}
      <Pagination {page} {lang} hasPrevious={page > 1} hasNext={page < pages}
        label={t("users")} previousLabel={t("queuePrevious")} nextLabel={t("queueNext")}
        previous={() => requestedPage = page - 1} next={() => requestedPage = page + 1}/>
    {/if}
  {:catch}
    <DesignMessage error text={t("usersLoadError")}/>
    <Button onclick={() => users = load()}>{t("retry")}</Button>
  {/await}
</Card>
<Dialog bind:this={dialog} compact headingIcon={removing ? "trash" : "accounts"} label={t(action)} doneLabel={t("closeMenu")}>
  {#if target}
    <p>{t(removing ? "userDeletePrompt" : target.enabled ? "userDisablePrompt" : "userEnablePrompt").replace("{name}", () => target!.login)}</p>
    {#if error}<DesignMessage error text={t(error)}/>{/if}
    <div class="actions"><Button disabled={busy} onclick={() => dialog.close()}>{t("cancelEdit")}</Button>
      <Button variant={removing ? "danger" : "primary"} disabled={busy} onclick={apply}>{t(action)}</Button></div>
  {/if}
</Dialog>

<style>
  .users-list { margin-top: var(--space-sm); }
  th, td { padding: var(--space-sm) var(--space-md); }
  table .subscription { text-align: center; }
  .actions { display: flex; justify-content: flex-end; gap: var(--space-xs); }
  .empty { text-align: center; padding: var(--space-lg); color: var(--color-text-secondary); }
  .mobile-login { display: none; }
  @media (max-width: 600px) {
    table { display: block; }
    tbody { display: block; }
    thead { position: absolute; width: 1px; height: 1px; overflow: hidden; clip-path: inset(50%); }
    tbody tr { display: grid; grid-template-columns: minmax(0, 1fr) auto; align-items: center; column-gap: var(--space-sm); row-gap: 0;
      padding: var(--space-xs) var(--space-md); }
    tbody th, tbody td { padding: 0; }
    tbody th, .empty { grid-column: 1 / -1; }
    tbody th { text-align: start; white-space: normal; overflow-wrap: anywhere; }
    tbody .subscription { display: flex; flex-wrap: wrap; align-items: center; gap: var(--space-xs); text-align: start; }
    tbody .actions { gap: 0; }
    .desktop-email { display: none; }
    .mobile-login { display: inline; }
    .actions { flex-wrap: nowrap; }
  }
</style>
