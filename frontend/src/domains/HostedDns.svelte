<script lang="ts" module>
  /** crayon.email이 맡는 DNS: 고객은 네임서버만 바꾸고, 메일 레코드는 서버가 넣는다. */
  export type Hosted = {state: "none" | "pending" | "active"; name_servers: string[]; applied: boolean; problem: string | null};
</script>

<script lang="ts">
  import {onMount} from "svelte";
  import {api, ApiError} from "../services/api";
  import Button from "../design/DesignButton.svelte";
  import Message from "../design/DesignMessage.svelte";
  import SketchCard from "../design/Widgets/SketchCard.svelte";
  import {copyText} from "../services/clipboard";
  import {verificationDelayMs} from "./verification-delay";
  let {domain, t, provider = "", offer = true, info = $bindable()}: {
    domain: number;
    t: (key: string) => string;
    /** 지금 DNS를 관리하는 곳: 업체별 네임서버 변경 안내에 쓴다. */
    provider?: string;
    /** 아직 시작하지 않았을 때 맡기기를 권할지(원클릭이 되면 권하지 않는다). */
    offer?: boolean;
    /** 서버가 맡기기를 지원하지 않으면 null. */
    info?: Hosted | null;
  } = $props();
  const endpoint = $derived("domains/" + domain + "/dns/hosted");
  let busy = $state(false), error = $state(""), copied = $state(""), notice = $state("");
  let alive = false, attempts = 0, timer: ReturnType<typeof setTimeout>;

  async function load() {
    clearTimeout(timer);
    try {
      info = await api<Hosted | null>(endpoint);
      error = "";
    } catch (e) { error = e instanceof ApiError ? e.code : "network"; }
    // 네임서버가 바뀌어 레코드가 들어갈 때까지 자동으로 다시 확인한다.
    if (alive && info && info.state !== "none" && !(info.state === "active" && info.applied))
      timer = setTimeout(load, verificationDelayMs(++attempts));
  }
  async function begin() {
    if (busy) return;
    busy = true;
    error = "";
    try {
      info = await api<Hosted>(endpoint, "POST");
      attempts = 0;
      timer = setTimeout(load, verificationDelayMs(++attempts));
    } catch (e) { error = e instanceof ApiError ? e.code : "network"; }
    finally { busy = false; }
  }
  async function copy(value: string) {
    notice = await copyText(value);
    copied = notice === "dnsCopied" ? value : "";
  }
  onMount(() => { alive = true; void load(); return () => { alive = false; clearTimeout(timer); }; });
</script>

{#if info?.state === "none" && offer}
  <SketchCard tone="yellow">
    <strong class="title">{t("hostedTitle")}</strong>
    <p>{t("hostedIntro")}</p>
    <p>{t("hostedWarning")}</p>
    <span><Button disabled={busy} onclick={begin}>{t(busy ? "loading" : "hostedStart")}</Button></span>
  </SketchCard>
{:else if info?.state === "pending"}
  <strong class="title">{t("hostedChangeNs")}</strong>
  <ol class="servers">
    {#each info.name_servers as server}
      <li><Button variant="plain" size="small" code width="fill" icon={copied === server ? "check" : "copy"} onclick={() => copy(server)}>{server}</Button></li>
    {/each}
  </ol>
  {#if info.name_servers.some(server => server.endsWith(".cloudflare.com"))}<p class="note">{t("hostedViaCloudflare")}</p>{/if}
  <p>{t(provider === "Gabia" ? "hostedGuideGabia" : "hostedGuide")}</p>
  <p class="note">{t("hostedWaitNote")}</p>
{/if}
{#if info?.problem}<Message error text={t("hostedApplyFailed")}/>{/if}
{#if error}<Message error text={t(error)}/>{/if}
{#if notice && notice !== "dnsCopied"}<Message error text={t(notice)}/>{/if}

<style>
  p { margin: 0; }
  .title { font-family: var(--font-hand); font-size: var(--text-headline-size); line-height: var(--text-headline-line); }
  .servers { display: grid; gap: var(--space-sm); margin: 0; padding: 0; list-style: none; }
  .note { color: var(--color-text-secondary); }
</style>
