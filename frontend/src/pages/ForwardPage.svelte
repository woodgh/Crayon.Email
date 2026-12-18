<script lang="ts">
  import { onMount } from "svelte";
  import { api, ApiError } from "../services/api";
  import type { Destination } from "../mailbox/ClientSettings.svelte";
  import ForwardDestination from "../mailbox/ForwardDestination.svelte";
  import DesignMessage from "../design/DesignMessage.svelte";
  import SketchCard from "../design/Widgets/SketchCard.svelte";

  let { t, account, code = "", used }: {
    t: (key: string) => string;
    /** 확인 코드를 한 번 썼다. 다시 열 때 같은 코드로 확인하지 않게 지운다. */
    account?: number;
    used?: () => void;
    /** 확인 메일의 링크로 들어왔을 때의 확인 코드. 있으면 열리자마자 확인한다. */
    code?: string;
  } = $props();
  const accountQuery = $derived(account === undefined ? "" : "?account=" + account);
  let destination = $state<Destination | null>(null);
  let busy = $state(false), error = $state(""), notice = $state("");

  async function act(fn: () => Promise<void>) {
    busy = true; error = "";
    try { await fn(); }
    catch (e) { error = e instanceof ApiError ? e.code : "network"; }
    finally { busy = false; }
  }
  onMount(() => act(async () => {
    // 코드를 먼저 받아 둔다. used()가 부모 값을 지우면 code도 빈 값이 된다.
    const linkCode = code;
    if (linkCode) used?.();
    try {
      if (linkCode) {
        await api("mail/forward-destination/confirm", "POST", { code: linkCode });
        notice = t("forwardLinkConfirmed");
      }
    } finally {
      // 확인에 실패해도 현재 상태와 입력란은 보여 준다.
      destination = await api<Destination>("mail/forward-destination" + accountQuery);
    }
    // 링크로 확인한 주소는 바로 전달을 켠다. 다시 끄려면 아래 단추를 쓴다.
    if (linkCode && destination.verified && !destination.enabled) {
      await api("mail/forward-destination/active", "POST", { address: destination.verified });
      destination = await api<Destination>("mail/forward-destination" + accountQuery);
    }
  }));
  const active = $derived(!!destination?.enabled && !!destination.verified);
</script>

<div class="ForwardPage stack">
  <p class="intro">{t("forwardIntro")}</p>
  {#if notice}<DesignMessage text={notice}/>{/if}
  {#if error}<DesignMessage text={t(error)} error/>{/if}
  {#if destination}
    <SketchCard tone={active ? "green" : "yellow"}>
      <p class="state"><strong>{t(active ? "forwardActive" : "forwardInactive")}</strong></p>
      {#if active}<p class="target">{destination.verified}</p>{/if}
    </SketchCard>
    <ForwardDestination {account} bind:destination {busy} {act} {t}/>
  {/if}
</div>

<style>
  .ForwardPage {
    max-width: var(--breakpoint-regular);
  }
  .intro {
    color: var(--color-text-secondary);
  }
  .state,
  .target {
    margin: 0;
  }
  .target {
    font-family: var(--font-family-mono);
    overflow-wrap: anywhere;
  }
</style>
