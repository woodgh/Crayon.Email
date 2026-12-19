<script lang="ts">
  import DesignMessage from "../design/DesignMessage.svelte";
  import { onMount } from "svelte";
  import { api, ApiError, savedSecret } from "../services/api";
  import Field from "../design/DesignTextField.svelte";
  import Password from "../design/DesignPasswordField.svelte";
  import Button from "../design/DesignButton.svelte";
  import Dialog from "../design/DesignDialog.svelte";
  import Card from "../design/DesignCard.svelte";
  import Dropdown from "../design/DesignDropdownButton.svelte";

  import DangerZone from "../design/Widgets/DangerZone.svelte";
  import HeadingLabel from "../design/Widgets/HeadingLabel.svelte";
  import DesignTable from "../design/DesignTable.svelte";
  import { formatBytes } from "../services/format";

  type UsageRow = {name: string; used?: number | null; total?: number | null; limit?: string};
  const readUsage = () => api<UsageRow[]>("system/storage/usage");
  let usage = $state(readUsage());
  let { t, lang }: { lang: string; t: (key: string) => string } = $props();
  let active = $state("sqlite");
  let target = $state("sqlite");
  let project = $state(""), account = $state(""), database = $state(""), credential = $state("");
  // The server keeps the token; it only says whether one is saved. A blank field keeps it.
  let savedCredential = $state(false);
  let bucket = $state("");
  function setBucket(value: string) {
    const endpoint = /^https:\/\/([a-f0-9]{32})\.r2\.cloudflarestorage\.com\/([a-z0-9][a-z0-9-]{1,61}[a-z0-9])\/?$/i.exec(value.trim());
    if (endpoint) {
      account = endpoint[1].toLowerCase();
      bucket = endpoint[2].toLowerCase();
    } else {
      bucket = value;
    }
  }
  let clipboardStatus = $state("");
  let checking = $state(false), result = $state("");
  let migrated = $state(0), migrating = $state(false), migrationStatus = $state("");
  let savedD1 = $state<{account: string; database: string; bucket: string} | null>(null);
  const destinationReady = $derived(target === "d1r2" && savedD1 && savedD1.account === account.trim().toLowerCase() && savedD1.database === database.trim().toLowerCase() && savedD1.bucket === bucket.trim());
  async function migrateLocal() {
    if (!destinationReady || !savedD1 || migrating || checking) return;
    const destination = { ...savedD1 };
    migrating = true;
    migrated = 0;
    migrationStatus = "migrationRunning";
    let after = "";
    try {
      for (;;) {
        const next = await api<string | null>("system/storage/migrate", "POST", { ...destination, after });
        if (next === null) break;
        after = next;
        migrated++;
      }
      migrationStatus = "migrationDone";
    } catch {
      migrationStatus = "migrationFailed";
    } finally {
      migrating = false;
      usage = readUsage();
    }
  }
  let loading = $state(true);
  let loadFailed = $state(false);
  type Prepared = { provider: "d1"; account: string; database: string; bucket?: string } | { provider: "postgres"; project: string };
  async function loadPrepared() {
    loading = true;
    loadFailed = false;
    try {
      const saved = await api<(Prepared & { saved?: boolean }) | null>("system/storage/prepared");
      if (saved) {
        target = saved.provider;
        credential = "";
        savedCredential = saved.saved === true;
        if (savedCredential) active = saved.provider;
        if (saved.provider === "d1") {
          target = "d1r2";
          bucket = saved.bucket ?? "";
          if (savedCredential && bucket) { active = target; savedD1 = {account: saved.account, database: saved.database, bucket}; }
          account = saved.account;
          database = saved.database;
        } else {
          project = saved.project;
        }
      }
    } catch {
      loadFailed = true;
    } finally {
      loading = false;
    }
  }
  onMount(() => { void loadPrepared(); });
  let resetDialog: Dialog;
  let resetting = $state(false), resetMessage = $state("");
  async function resetUsers() {
    if (resetting) return;
    resetting = true;
    resetMessage = "";
    try {
      await api("system/storage/reset-users", "POST");
      usage = readUsage();
      resetDialog.close();
      resetMessage = "userResetDone";
    } catch (error) {
      resetMessage = error instanceof ApiError ? error.code : "network";
    } finally { resetting = false; }
  }
  let statusDialog: Dialog;
  async function reveal() {
    const scope = target === "postgres" ? {provider:"postgres", project:project.trim()} :
      {provider:"d1", account:account.trim(), database:database.trim(), bucket:bucket.trim()};
    try { return await savedSecret("system/storage", {...scope, credential:""}); }
    catch { clipboardStatus = "dbCheckFailed"; }
  }
  async function check() {
    statusDialog.open();
    if (checking) return;
    checking = true;
    result = "";
    try {
      if (target === "sqlite") {
        await api("system/storage/prepared", "DELETE");
        active = "sqlite";
        savedD1 = null;
        savedCredential = false;
        usage = readUsage();
        result = "dbCheckPassed";
        return;
      }
      const scope: Prepared = target === "postgres" ? {provider: "postgres", project: project.trim()} : {provider: "d1", account: account.trim(), database: database.trim(), bucket: bucket.trim()};
      await api("system/storage/initialize", "POST", {...scope, credential});
      savedCredential = true;
      credential = "";
      active = target;
      savedD1 = scope.provider === "d1" && scope.bucket ? {account: scope.account.toLowerCase(), database: scope.database.toLowerCase(), bucket: scope.bucket} : null;
      migrationStatus = "";
      usage = readUsage();
      result = target === "d1r2" ? "objectStoreReady" : "dbCheckPassed";
    } catch (error) {
      const known = ["r2CheckFailed", "r2AccessDenied", "r2NotFound", "storageSaveFailed", "dbInvalidInput", "dbAccessDenied", "dbNotFound", "dbTimedOut", "dbSetupRejected", "pilotPrivateBucket", "pilotMailboxMissing", "network"];
      result = error instanceof ApiError && known.includes(error.code) ? error.code : "dbCheckFailed";
    } finally {
      checking = false;
    }
  }
  const databases = $derived([
    { value: "sqlite", name: t("dbLocal") },
    { value: "postgres", name: "Supabase" },
    { value: "d1r2", name: "Cloudflare D1 + R2" },
  ]);
</script>

<Card title={t("storageMenu")} icon="limits">
  <div class="options">
    <div>
      <strong>{t("dbTarget")}</strong>
      {#if loadFailed}
        <DesignMessage error text={t("network")}/>
        <Button onclick={loadPrepared}>{t("retry")}</Button>
      {:else if loading}
        <progress aria-label={t("dbTarget")}></progress>
      {:else}
      <Dropdown options={databases} selected={target} label={t("dbTarget")} disabled={checking || migrating} change={value => { target = value; credential = ""; result = ""; }}/>
      {/if}
    </div>
    <section class="usage" aria-label={t("storageStats")}>
      <h3><HeadingLabel icon="limits" text={t("storageStats")}/></h3>
      {#await usage}
        <p role="status">{t("loading")}</p>
      {:then rows}
        <DesignTable>
          <table aria-label={t("storageStats")}>
            <thead><tr><th>{t("storageMeasured")}</th><th>{t("storageUsed")}</th><th>{t("storageTotal")}</th></tr></thead>
            <tbody>{#each rows as row}
              <tr><th scope="row">{row.name === "localVolume" ? t(row.name) : row.name}</th>
                <td>{row.used == null ? t("storageUnavailable") : formatBytes(row.used, lang)}</td>
                <td>{row.total != null ? formatBytes(row.total, lang) : t(row.limit ?? "storageUnavailable")}</td></tr>
            {/each}</tbody>
          </table>
        </DesignTable>
      {:catch}
        <DesignMessage text={t("storageUnavailable")}/>
        <Button variant="plain" onclick={() => { usage = readUsage(); }}>{t("retry")}</Button>
      {/await}
    </section>
    {#if target !== "sqlite"}
      <form onsubmit={event => { event.preventDefault(); void check(); }}>
        {#if target === "postgres"}
          <Field label="Supabase Project Ref" bind:value={project} disabled={checking || migrating}/>
        {:else}
          <Field label="Cloudflare Account ID" bind:value={account} disabled={checking || migrating}/>
          <Field label="D1 Database ID" bind:value={database} disabled={checking || migrating}/>
        {/if}
        {#if target === "d1r2"}
          <p>{t("objectStoreHelp")}</p>
          <Field label={t("pilotBucket")} bind:value={() => bucket, setBucket} disabled={checking || migrating}/>
        {/if}
        {#key JSON.stringify([target, project, account, database, bucket])}
        <Password loadSaved={savedCredential && target === active ? reveal : undefined} label={target === "postgres" ? "Supabase Management API Token" : "Cloudflare API Token"}
          copyLabel={t("copyMail")} copyStatus={status => { clipboardStatus = status; }}
          bind:value={credential} show={t("showToken")} hide={t("hideToken")} autocomplete="new-password" disabled={checking || migrating}
          hint={savedCredential && !credential ? t("storageTokenSaved") : undefined}/>
        {/key}
        {#if clipboardStatus}<DesignMessage text={t(clipboardStatus)}/>{/if}
        <div class="form-actions"><Button type="submit" variant="secondary" disabled={checking || migrating || (!credential.trim() && !savedCredential)}>{t(checking ? "dbCheckPending" : "dbCheck")}</Button></div>
      </form>
      {#if target === "d1r2"}
        <div class="form-actions"><Button variant="secondary" disabled={!destinationReady || checking || migrating} onclick={migrateLocal}>{t("migrateLocal")}</Button></div>
        {#if migrationStatus}<DesignMessage text={t(migrationStatus).replace("{count}", migrated.toLocaleString(lang))}/>{/if}
      {/if}
    {:else if active !== "sqlite"}
      <div class="form-actions"><Button disabled={checking || migrating} onclick={check}>{t("saveShort")}</Button></div>
    {/if}
    <DangerZone title={t("domainDangerZone")}>
      <div class="reset-action">
        <p>{t("userResetImpact")}</p>
        <Button variant="danger" disabled={checking || migrating || resetting} onclick={() => { resetMessage = ""; resetDialog.open(); }}>{t("userReset")}</Button>
      {#if resetMessage}<DesignMessage text={t(resetMessage)}/>{/if}
      </div>
    </DangerZone>
  </div>
</Card>

<Dialog bind:this={resetDialog} compact headingIcon="warning" label={t("userReset")} doneLabel={t("closeMenu")}>
  <p>{t("userResetPrompt")}</p>
  {#if resetMessage}<DesignMessage error text={t(resetMessage)}/>{/if}
  <div class="form-actions">
    <Button variant="plain" destructive disabled={resetting} onclick={resetUsers}>{t("resetShort")}</Button>
  </div>
</Dialog>
<Dialog bind:this={statusDialog} compact label={t("dbCheck")} doneLabel={t("closeMenu")}>
  <p role="status" aria-atomic="true">{t(checking ? "dbCheckPending" : result)}</p>
</Dialog>

<style>
  .reset-action { display: grid; gap: var(--space-md); padding: var(--space-lg); }
  .reset-action p { margin: 0; color: var(--color-text-secondary); }
  .reset-action > :global(button) { justify-self: end; }
  .options, .options > div, form { display: grid; gap: var(--space-sm); }
  p[role="status"] { white-space: pre-line; }
  .usage { display: grid; gap: var(--space-sm); }
  .usage h3 { margin: 0; font-size: var(--text-callout-size); }
  th, td { padding: var(--space-sm) var(--space-md); }
  .form-actions { display: flex; justify-content: flex-end; }
  .options { gap: var(--space-lg); }
  p { margin: 0; color: var(--color-text-secondary); }
</style>
