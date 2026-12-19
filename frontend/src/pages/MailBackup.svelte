<script lang="ts">
  import { apiUrl } from "../services/cloudAuth";
  import DesignMessage from "../design/DesignMessage.svelte";
  import Card from "../design/DesignCard.svelte";
  import Button from "../design/DesignButton.svelte";
  import Field from "../design/DesignTextField.svelte";
  import Tabs from "../design/Widgets/SegmentTabs.svelte";

  let { t }: { t: (key: string) => string } = $props();
  let mode = $state("all");
  let start = $state("");
  let end = $state("");
  const invalidOrder = $derived(!!start && !!end && start > end);

  function midnight(date: string, nextDay = false) {
    const local = new Date(date + "T00:00:00");
    if (nextDay) local.setDate(local.getDate() + 1);
    return local.getTime() / 1000;
  }
</script>

<Card icon="backups" title={t("mailBackupTitle")} subtitle={t("mailBackupHelp")}>
  <form method="GET" action={apiUrl("account/mail-backup")}>
    <Tabs label={t("mailBackupTitle")} selected={mode} change={value => mode = value}
      items={[{value:"all", name:t("backupAllMail")}, {value:"period", name:t("backupPeriod")}]} />
    {#if mode === "period"}
      <div class="dates">
        <Field type="date" label={t("searchStart")} bind:value={start}/>
        <Field type="date" label={t("searchEnd")} bind:value={end}/>
      </div>
      {#if invalidOrder}<DesignMessage error text={t("searchDateOrder")}/>{/if}
      <input type="hidden" name="start" value={midnight(start)}/>
      <input type="hidden" name="until" value={midnight(end, true)}/>
    {/if}
    <div class="download">
      <Button type="submit" icon="download" disabled={mode === "period" && (!start || !end || invalidOrder)}>{t("accountMailBackup")}</Button>
    </div>
  </form>
</Card>

<style>
  form { display: grid; gap: var(--space-lg); }
  .dates { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: var(--space-md); }
  .download { display: flex; justify-content: flex-end; border-top: var(--size-border) solid var(--color-divider); padding-top: var(--space-md); }
  @media (max-width: 600px) { .dates { grid-template-columns: minmax(0, 1fr); } }
</style>
