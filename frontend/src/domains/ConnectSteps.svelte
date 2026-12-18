<script lang="ts">
  import { api } from "../services/api";
  import Button from "../design/DesignButton.svelte";
  import ManualConnection from "./ManualConnection.svelte";
  import DnsAuthority from "./DnsAuthority.svelte";
  import HostedDns, {type Hosted} from "./HostedDns.svelte";
  let { name, domain, t, received = $bindable(false), externalRefresh = false, checking = $bindable(false) }: {
    name: string;
    domain: number;
    t: (key: string) => string;
    /** 받기(MX·소유권)가 확인되면 true가 된다. */
    received?: boolean;
    externalRefresh?: boolean;
    checking?: boolean;
  } = $props();
  let manual = $state<ReturnType<typeof ManualConnection>>();
  export function refresh() { return manual?.verify(); }
  let provider = $state("");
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
{:else if !hosted && provider && provider !== "Generic" && provider !== "Cloudflare"}<p>{t((provider === "Gabia" || provider === "Porkbun" ? "dnsGuide" : "connectGuide") + provider)}</p>{/if}
{#key `${folded}:${hosted?.applied ?? false}`}<ManualConnection bind:this={manual} bind:checking {externalRefresh} {domain} {t} {folded} extra={nameservers} bind:received/>{/key}

<style>
  p { margin: 0; }
</style>
