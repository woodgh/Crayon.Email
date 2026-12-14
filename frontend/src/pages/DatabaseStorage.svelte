<script lang="ts">
  import { onMount } from "svelte";
  import { api, ApiError } from "../services/api";
  import Field from "../design/DesignTextField.svelte";
  import Password from "../design/DesignPasswordField.svelte";
  import Button from "../design/DesignButton.svelte";
  import Dialog from "../design/DesignDialog.svelte";
  import Card from "../design/DesignCard.svelte";
  import Dropdown from "../design/DesignDropdownButton.svelte";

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
  let loading = $state(true);
  let loadFailed = $state(false);
  type Prepared = { provider: "d1"; account: string; database: string; bucket?: string } | { provider: "postgres"; project: string };
  async function loadPrepared() {
    loading = true;
    loadFailed = false;
    try {
      const saved = await api<(Prepared & { credential?: string }) | null>("system/storage/prepared");
      if (saved) {
        target = saved.provider;
        credential = saved.credential ?? "";
        if (credential) active = saved.provider;
        if (saved.provider === "d1") {
          target = "d1r2";
          bucket = saved.bucket ?? "";
          if (credential && bucket) active = target;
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
  let statusDialog: Dialog;
  async function check() {
    statusDialog.open();
    if (checking) return;
    checking = true;
    result = "";
    try {
      if (target === "sqlite") {
        await api("system/storage/prepared", "DELETE");
        active = "sqlite";
        usage = readUsage();
        result = "dbCheckPassed";
        return;
      }
      const scope: Prepared = target === "postgres" ? {provider: "postgres", project: project.trim()} : {provider: "d1", account: account.trim(), database: database.trim(), bucket: bucket.trim()};
      await api("system/storage/initialize", "POST", {...scope, credential});
      active = target;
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
        <p role="alert">{t("network")}</p>
        <Button onclick={loadPrepared}>{t("retry")}</Button>
      {:else if loading}
        <progress aria-label={t("dbTarget")}></progress>
      {:else}
      <Dropdown options={databases} selected={target} label={t("dbTarget")} disabled={checking} change={value => { target = value; credential = ""; result = ""; }}/>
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
        <p role="status">{t("storageUnavailable")}</p>
        <Button variant="plain" onclick={() => { usage = readUsage(); }}>{t("retry")}</Button>
      {/await}
    </section>
    {#if target !== "sqlite"}
      <form onsubmit={event => { event.preventDefault(); void check(); }}>
        {#if target === "postgres"}
          <Field label="Supabase Project Ref" bind:value={project} disabled={checking}/>
        {:else}
          <Field label="Cloudflare Account ID" bind:value={account} disabled={checking}/>
          <Field label="D1 Database ID" bind:value={database} disabled={checking}/>
        {/if}
        {#if target === "d1r2"}
          <p>{t("objectStoreHelp")}</p>
          <Field label={t("pilotBucket")} bind:value={() => bucket, setBucket} disabled={checking}/>
        {/if}
        <Password label={target === "postgres" ? "Supabase Management API Token" : "Cloudflare API Token"}
          copyLabel={t("copyMail")} copyStatus={status => { clipboardStatus = status; }}
          bind:value={credential} show={t("showToken")} hide={t("hideToken")} autocomplete="new-password" disabled={checking}/>
        {#if clipboardStatus}<p role="status">{t(clipboardStatus)}</p>{/if}
        <div class="form-actions"><Button type="submit" variant="secondary" disabled={checking || !credential.trim()}>{t(checking ? "dbCheckPending" : "dbCheck")}</Button></div>
      </form>
    {:else if active !== "sqlite"}
      <div class="form-actions"><Button disabled={checking} onclick={check}>{t("saveShort")}</Button></div>
    {/if}
  </div>
</Card>

<Dialog bind:this={statusDialog} compact label={t("dbCheck")} doneLabel={t("closeMenu")}>
  <p role="status" aria-atomic="true">{t(checking ? "dbCheckPending" : result)}</p>
</Dialog>

<style>
  .options, .options > div, form { display: grid; gap: var(--space-sm); }
  p[role="status"] { white-space: pre-line; }
  .usage { display: grid; gap: var(--space-sm); }
  .usage h3 { margin: 0; font-size: var(--text-callout-size); }
  th, td { padding: var(--space-sm) var(--space-md); }
  .form-actions { display: flex; justify-content: flex-end; }
  .options { gap: var(--space-lg); }
  p { margin: 0; color: var(--color-text-secondary); }
</style>
