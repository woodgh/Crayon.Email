<script lang="ts">
  import { onMount } from "svelte";
  import { api, ApiError } from "../services/api";
  import Field from "../design/DesignTextField.svelte";
  import Password from "../design/DesignPasswordField.svelte";
  import Button from "../design/DesignButton.svelte";
  import Dialog from "../design/DesignDialog.svelte";
  import Card from "../design/DesignCard.svelte";
  import Dropdown from "../design/DesignDropdownButton.svelte";

  let { t }: { t: (key: string) => string } = $props();
  let active = $state("sqlite");
  let target = $state("sqlite");
  let project = $state(""), account = $state(""), database = $state(""), credential = $state("");
  let bucket = $state(""), address = $state("");
  function setBucket(value: string) {
    const endpoint = /^https:\/\/([a-f0-9]{32})\.r2\.cloudflarestorage\.com\/([a-z0-9][a-z0-9-]{1,61}[a-z0-9])\/?$/i.exec(value.trim());
    if (endpoint) {
      account = endpoint[1].toLowerCase();
      bucket = endpoint[2].toLowerCase();
    } else {
      bucket = value;
    }
  }
  let report = $state<{snapshot: string; folders: number; messages: number}>();
  let checking = $state(false), result = $state("");
  let loading = $state(true);
  let loadFailed = $state(false);
  type Prepared = { provider: "d1"; account: string; database: string } | { provider: "postgres"; project: string };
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
    report = undefined;
    try {
      if (target === "pilot") {
        report = await api("system/storage/pilot", "POST", {
          account: account.trim(), database: database.trim(), bucket: bucket.trim(),
          address: address.trim(), credential: credential.trim()
        });
        result = "pilotDone";
        return;
      }
      if (target === "sqlite") {
        await api("system/storage/prepared", "DELETE");
        active = "sqlite";
        result = "dbCheckPassed";
        return;
      }
      const scope: Prepared = target === "postgres" ? {provider: "postgres", project: project.trim()} : {provider: "d1", account: account.trim(), database: database.trim()};
      await api("system/storage/initialize", "POST", {...scope, credential});
      active = scope.provider;
      result = "dbCheckPassed";
    } catch (error) {
      const known = ["dbInvalidInput", "dbAccessDenied", "dbNotFound", "dbTimedOut", "dbSetupRejected", "pilotPrivateBucket", "pilotMailboxMissing", "network"];
      result = error instanceof ApiError && known.includes(error.code) ? error.code : "dbCheckFailed";
    } finally {
      checking = false;
    }
  }
  const databases = $derived([
    { value: "sqlite", name: t("dbLocal") },
    { value: "postgres", name: "Supabase" },
    { value: "d1", name: "Cloudflare D1" },
    { value: "pilot", name: t("pilotTitle") },
  ]);
</script>

<Card title={t("storageMenu")} icon="limits">
  <div class="options">
    <div>
      <strong>{t("dbActive")}</strong>
      <span>{databases.find(db => db.value === active)?.name}</span>
    </div>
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
    {#if target !== "sqlite"}
      <form onsubmit={event => { event.preventDefault(); void check(); }}>
        {#if target === "postgres"}
          <Field label="Supabase Project Ref" bind:value={project} disabled={checking}/>
        {:else}
          <Field label="Cloudflare Account ID" bind:value={account} disabled={checking}/>
          <Field label="D1 Database ID" bind:value={database} disabled={checking}/>
        {/if}
        {#if target === "pilot"}
          <p>{t("pilotHelp")}</p>
          <Field label={t("pilotBucket")} bind:value={() => bucket, setBucket} disabled={checking}/>
          <Field type="email" label={t("pilotAddress")} bind:value={address} disabled={checking}/>
        {/if}
        <Password label={target === "postgres" ? "Supabase Management API Token" : "Cloudflare API Token"}
          bind:value={credential} show={t("showToken")} hide={t("hideToken")} autocomplete="new-password" disabled={checking}/>
        <div class="form-actions"><Button type="submit" variant="secondary" disabled={checking || !credential.trim()}>{t(checking ? "dbCheckPending" : target === "pilot" ? "pilotStart" : "dbCheck")}</Button></div>
      </form>
    {:else if active !== "sqlite"}
      <div class="form-actions"><Button disabled={checking} onclick={check}>{t("saveShort")}</Button></div>
    {/if}
  </div>
</Card>

<Dialog bind:this={statusDialog} compact label={t(target === "pilot" ? "pilotTitle" : "dbCheck")} doneLabel={t("closeMenu")}>
  <p role="status" aria-atomic="true">{t(checking ? (target === "pilot" ? "pilotRunning" : "dbCheckPending") : result)}</p>
  {#if report}
    <p>{t("pilotCounts").replace("{folders}", String(report.folders)).replace("{messages}", String(report.messages))}</p>
    <code>{report.snapshot}</code>
  {/if}
</Dialog>

<style>
  .options, .options > div, form { display: grid; gap: var(--space-sm); }
  code { overflow-wrap: anywhere; }
  p[role="status"] { white-space: pre-line; }
  .form-actions { display: flex; justify-content: flex-end; }
  .options { gap: var(--space-lg); }
  p { margin: 0; color: var(--color-text-secondary); }
</style>
