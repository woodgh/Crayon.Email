<script lang="ts">
  import { onDestroy, onMount } from "svelte";
  import { api, ApiError } from "../services/api";
  import AuthPanel from "../design/Widgets/AuthPanel.svelte";
  import Badge from "../design/DesignBadge.svelte";
  import Button from "../design/DesignButton.svelte";

  /**
   * Polar 결제·구독 관리 화면에서 /return 으로 돌아왔을 때 보여 주는 복귀 화면.
   * checkout_id 가 함께 오면 Polar 상태 반영 지연을 고려해 몇 차례 다시 확인한다.
   */
  let {
    t,
    mode = "return",
    home,
    signIn,
  }: {
    t: (key: string) => string;
    mode?: "return" | "success";
    home: () => void;
    signIn: () => void;
  } = $props();

  type Status = "checking" | "active" | "pending" | "cancelled" | "unauthenticated" | "failed";
  let status = $state<Status>("checking");
  let portalBusy = $state(false);
  let portalError = $state("");
  let hasCheckout = $state(false);
  let alive = true;

  async function check(retries = 0) {
    status = "checking";
    portalError = "";
    for (let attempt = 0; attempt <= retries; attempt++) {
      if (!alive) return;
      try {
        const res = await api<{ paid: boolean }>("account/subscription");
        if (!alive) return;
        if (res.paid) {
          status = "active";
          return;
        }
        if (attempt < retries) {
          await new Promise((resolve) => setTimeout(resolve, 1500));
          continue;
        }
        status = hasCheckout ? "pending" : "cancelled";
        return;
      } catch (e) {
        if (!alive) return;
        if (e instanceof ApiError && e.status === 401) {
          status = "unauthenticated";
          return;
        }
        status = "failed";
        return;
      }
    }
  }

  async function openPortal() {
    if (portalBusy) return;
    portalBusy = true;
    portalError = "";
    try {
      const { url } = await api<{ url: string }>("account/subscription/session", "POST", {});
      window.location.assign(url);
    } catch {
      portalError = t("billingUnavailable");
      portalBusy = false;
    }
  }

  onMount(() => {
    hasCheckout = mode === "success" || new URLSearchParams(location.search).has("checkout_id");
    void check(hasCheckout ? 3 : 0);
  });
  onDestroy(() => {
    alive = false;
  });

  const title = $derived(
    status === "checking" ? t("billingReturnCheckingTitle")
      : status === "active" ? t("billingReturnActiveTitle")
      : status === "pending" ? t("billingReturnPendingTitle")
      : status === "cancelled" ? t("billingReturnCancelledTitle")
      : status === "unauthenticated" ? t("billingReturnSignInTitle")
      : t("billingReturnFailedTitle"),
  );
  const description = $derived(
    status === "checking" ? t("billingReturnCheckingBody")
      : status === "active" ? t("billingReturnActiveBody")
      : status === "pending" ? t("billingReturnPendingBody")
      : status === "cancelled" ? t("billingReturnCancelledBody")
      : status === "unauthenticated" ? t("billingReturnSignInBody")
      : t("billingUnavailable"),
  );
</script>

<AuthPanel {title} {description} error={portalError || undefined}>
  <div class="return-body">
    {#if status === "active"}
      <div><Badge tone="success">{t("landingPlanProName")}</Badge></div>
    {:else if status === "pending"}
      <div><Badge tone="warning">{t("billingReturnPendingBadge")}</Badge></div>
    {/if}
    <div class="actions">
      {#if status === "unauthenticated"}
        <Button size="large" width="fill" onclick={signIn}>{t("signIn")}</Button>
      {:else if status === "checking"}
        <Button size="large" width="fill" disabled>{t("loading")}</Button>
      {:else if status === "active"}
        <Button size="large" width="fill" disabled={portalBusy} onclick={home}>{t("billingReturnHome")}</Button>
        <Button variant="secondary" size="large" width="fill" disabled={portalBusy} onclick={openPortal}>{t("billingManage")}</Button>
      {:else}
        <Button size="large" width="fill" disabled={portalBusy} onclick={() => void check(0)}>{t("retry")}</Button>
        <Button variant="secondary" size="large" width="fill" disabled={portalBusy} onclick={home}>{t("billingReturnHome")}</Button>
      {/if}
    </div>
  </div>
</AuthPanel>

<style>
  .return-body {
    display: grid;
    gap: var(--space-lg);
  }
  .actions {
    display: grid;
    gap: var(--space-sm);
  }
</style>
