<script lang="ts">
  import Button from "../design/DesignButton.svelte";
  import { copyText } from "../services/clipboard";
  import { recordResult, type CheckedRecord, type RecordRow } from "./setupGuide";

  let { domain, rows, checked, t }: {
    domain: string;
    rows: (RecordRow & {status?: string})[];
    checked: CheckedRecord[];
    t: (key: string) => string;
  } = $props();
  let notice = $state("");

  async function copyPrompt() {
    const records = rows.map(row => ({
      type: row.kind, name: row.fqdn, host: row.relative_name, value: row.value,
      priority: row.priority, status: t("dns_" + (row.status ?? recordResult(checked, row)?.status ?? "pending"))
    }));
    const prompt = t("dnsRecordPrompt").replace("{domain}", domain);
    notice = await copyText(prompt + "\n\n" + JSON.stringify(records, null, 2));
  }
</script>

<Button variant="plain" size="small" icon="wand" label={t("copyDnsPrompt")} onclick={copyPrompt}/>
{#if notice === "dnsCopyFailed"}<span role="status">{t(notice)}</span>{/if}
