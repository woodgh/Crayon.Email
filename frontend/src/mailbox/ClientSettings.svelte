<script module lang="ts">
  export type Destination = { domain_verification_required?: boolean; enabled: boolean; verified: string | null; pending: string | null; expires_at: number | null };
  import type { Listener } from "./clientEndpoint";
  export type Settings = {
    email: string;
    app_password_required: boolean;
    storage: { used: string; limit: string | null };
    hostname: string | null;
    imap: Listener[];
    submission: Listener[];
  };
</script>

<script lang="ts">
  import { apiUrl } from "../services/cloudAuth";
  import DesignMessage from "../design/DesignMessage.svelte";
  import PageTitle from "../design/Widgets/PageTitle.svelte";
  import { formatUnit } from "../services/format";
  import { clientEndpoint } from "./clientEndpoint";
  import ForwardDestination from "./ForwardDestination.svelte";
  import Button from "../design/DesignButton.svelte";
  import { copyText } from "../services/clipboard";
  let {
    settings, destination = $bindable(), busy, act, error,
    t, lang,
    close,
  }: { lang: string; settings: Settings; destination: Destination; busy: boolean; error: string; act: (fn: () => Promise<void>) => Promise<void>; t: (key: string) => string; close: () => void } =
    $props();
  let notice = $state("");
  const used = $derived(BigInt(settings.storage.used));
  const limit = $derived(settings.storage.limit === null ? null : BigInt(settings.storage.limit));
  const authHelp = $derived(t(settings.app_password_required ? "clientAppAuth" : "clientAuth"));
  const services = ["imap", "submission"] as const;
  async function copy() {
    const lines = [t("username") + " · " + settings.email, authHelp];
    for (const service of services) {
      if (!settings[service].length)
        lines.push(t(service) + " · " + t("clientDisabled"));
      for (const row of settings[service]) {
        lines.push(
          t(service) +
            " · " +
            clientEndpoint(row, t) +
            (row.local_host ? " · " + t("clientLoopback") : ""),
        );
      }
    }
    notice = await copyText(lines.join("\n"));
  }
</script>

<section>
  <PageTitle title={t("clientSettings")}/>
  <p>{t("username")} · <code>{settings.email}</code></p>
  <p>{authHelp}</p>
  <!-- 설정 파일은 다른 기기에서 닿는 서버 주소로만 만든다(이 컴퓨터 전용 주소뿐이면 서버가 거절한다). -->
  {#if settings.imap.some(row => !row.local_host) && settings.submission.some(row => !row.local_host)}
    <h2>{t("clientAppleProfile")}</h2>
    <p>{t("clientAppleHelp")}</p>
    <Button icon="download" onclick={() => location.assign(apiUrl("mail/apple-profile"))}>{t("clientAppleProfile")}</Button>
  {/if}
  {#each services as service}
    <h2>{t(service)}</h2>
    {#each settings[service] as row}
      <p>
        <code>{clientEndpoint(row, t)}</code>{#if row.local_host}
          · {t("clientLoopback")}{/if}
      </p>
    {:else}
      <p>{t("clientDisabled")}</p>
    {/each}
  {/each}
  {#if settings.imap.length || settings.submission.length}
    <p>{t("clientNetworkHelp")}</p>
    <Button variant="secondary" onclick={copy}>{t("clientCopy")}</Button>
    {#if notice}<DesignMessage text={t(notice)}/>{/if}
  {/if}
  <h2>{t("mailboxStorage")}</h2>
  <p>{t("limitsUsed")} · {formatUnit(used, "byte", lang)}</p>
  <p>{t("limitsStorage")} · {limit === null ? t("noStorageLimit") : formatUnit(limit, "byte", lang)}</p>
  {#if limit !== null}
    <p>{t("mailboxAvailable")} · {formatUnit(limit > used ? limit - used : 0n, "byte", lang)}</p>
  {/if}
  <h2>{t("forwardDestination")}</h2>
  <ForwardDestination bind:destination {busy} {act} {t}/>
  {#if error}<DesignMessage error text={t(error)}/>{/if}
  <Button variant="plain" disabled={busy} onclick={close}>{t("back")}</Button>
</section>
