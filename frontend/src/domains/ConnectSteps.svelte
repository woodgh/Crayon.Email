<script lang="ts">
  import DesignMessage from "../design/DesignMessage.svelte";
  import { api, ApiError } from "../services/api";
  import Button from "../design/DesignButton.svelte";
  import Password from "../design/DesignPasswordField.svelte";
  import ManualConnection from "./ManualConnection.svelte";
  import DnsAuthority from "./DnsAuthority.svelte";
  import HostedDns, {type Hosted} from "./HostedDns.svelte";
  let { name, domain, t, received = $bindable(false) }: {
    name: string;
    domain: number;
    t: (key: string) => string;
    /** 받기(MX·소유권)가 확인되면 true가 된다. */
    received?: boolean;
  } = $props();
  type Change = {type: string; name: string; before: string | null; after: string | null};
  let provider = $state("");
  let credential = $state(""), message = $state(""), busy = $state(false);
  let preview = $state<Change[] | null>(null);
  let approvalUrl = $state("");
  /** crayon.email이 DNS를 맡는 상태. 서버가 지원하지 않으면 null. */
  let hosted = $state<Hosted | null>();
  const hostedStarted = $derived(!!hosted && hosted.state !== "none");
  /** 원클릭은 맡기기를 시작하지 않았을 때만 권한다. */
  const oneClick = $derived(!!approvalUrl && !hostedStarted);
  /** 레코드 값은 접고 상태만 보이는 경우: 원클릭이나 맡기기를 쓸 수 있을 때. */
  const folded = $derived(oneClick || !!hosted);
  const nameservers = $derived(hostedStarted ? [{label: "checkNameservers", state: hosted?.state === "active" ? "done" as const : "waiting" as const}] : []);

  $effect(() => {
    const id = domain;
    approvalUrl = "";
    if (provider !== "Cloudflare") return;
    let active = true;
    api<string | null>("domains/" + id + "/dns/domain-connect", "POST")
      .then(url => { if (active) approvalUrl = url ?? ""; }).catch(() => {});
    return () => { active = false; };
  });
  async function connect() {
    if (busy || !credential.trim()) return;
    busy = true;
    message = "";
    try {
      const applying = preview !== null;
      const changes = await api<Change[]>("domains/" + domain + "/dns/cloudflare", "POST", {credential, approved: preview});
      if (applying || changes.length === 0) {
        credential = "";
        preview = null;
        message = "cfReady";
      } else preview = changes;
    } catch (e) {
      preview = null;
      message = e instanceof ApiError ? e.code : "network";
    } finally { busy = false; }
  }
</script>

<!-- 도메인 연결 내용: DNS 업체 안내 → 받기 두 줄(자동 확인) → 받기 확인 뒤 보내기. 등록 창과 개요의 연결 창이 함께 쓴다. -->
<DnsAuthority {name} {t} {oneClick} note={hosted?.state === "active" ? "authorityHostedActive" : hosted && !oneClick ? "authorityNow" : ""} bind:provider/>
<!-- 원클릭 승인이 되면 단추 하나만 보이고, 레코드는 "직접 넣기" 안에 접힌다. -->
<!-- 맡기기: 네임서버만 바꾸면 레코드는 서버가 넣는다. 원클릭이 되면 권하지 않는다. -->
<HostedDns {domain} {t} {provider} offer={!oneClick} bind:info={hosted}/>
{#if oneClick}
  {#if !received}
    <p>{t("connectMxReplace")}</p>
    <Button onclick={() => window.location.assign(approvalUrl)}>{t("connectDomain")}</Button>
  {/if}
{:else if !hosted && provider && provider !== "Generic"}<p>{t((provider === "Gabia" || provider === "Porkbun" ? "dnsGuide" : "connectGuide") + provider)}</p>{/if}
{#key `${folded}:${hosted?.applied ?? false}`}<ManualConnection {domain} {t} {folded} extra={nameservers} bind:received/>{/key}
{#if message === "cfReady"}<DesignMessage text={t(message)}/>{/if}
{#if provider === "Cloudflare" && !hostedStarted}
  <details><summary>{t("advancedSettings")}</summary>
    {#if preview === null}
      <p>{t("cfTokenHelp")}</p>
      <Password label="Cloudflare API Token" show={t("showToken")} hide={t("hideToken")} bind:value={credential} disabled={busy} autocomplete="off"/>
    {:else}
      <p>{t("cfReview")}</p>
      <ul>{#each preview as change}
        <li><b>{change.type} · {change.name}</b><br/>{change.before ?? "—"} → {change.after ?? "—"}</li>
      {/each}</ul>
    {/if}
    {#if preview !== null}<DesignMessage text={t("connectMxReplace")}/>{/if}
    {#if message && message !== "cfReady"}<DesignMessage error text={t(message)}/>{/if}
    <Button disabled={busy || !credential.trim()} onclick={connect}>{t(busy ? "loading" : preview === null ? "cfPreview" : "cfApply")}</Button>
  </details>
{/if}

<style>
  p { margin: 0; }
  details { display: grid; gap: var(--space-md); }
  li { overflow-wrap: anywhere; margin-bottom: var(--space-sm); }
</style>
