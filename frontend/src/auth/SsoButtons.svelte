<script lang="ts">
  import { onMount } from "svelte";
  import { api } from "../services/api";
  import Button from "../design/DesignButton.svelte";
  /** 로그인 화면 아래의 SSO 단추. 등록된 제공자가 없으면 아무것도 그리지 않는다. */
  let { t, busy }: { t: (key: string) => string; busy: boolean } = $props();
  let providers = $state<{ id: number; name: string }[]>([]);
  onMount(() => {
    api<{ id: number; name: string }[]>("sso").then((list) => (providers = list), () => {});
  });
</script>

{#if providers.length}
  <div class="SsoButtons">
    <p class="or"><span>{t("signInOr")}</span></p>
    {#each providers as provider (provider.id)}
      <!-- 브라우저 전체가 제공자로 이동했다가 돌아와야 해서 fetch가 아니라 주소 이동이다. -->
      <Button variant="secondary" size="large" width="fill" icon="security" disabled={busy}
        onclick={() => location.assign("/api/sso/" + provider.id + "/start")}>{t("signInWithSso").replace("{name}", provider.name)}</Button>
    {/each}
  </div>
{/if}

<style>
  .SsoButtons {
    display: grid;
    gap: var(--space-sm);
  }
  .or {
    display: flex;
    align-items: center;
    gap: var(--space-sm);
    margin: 0;
    color: var(--color-text-secondary);
    font-size: var(--text-caption-size);
  }
  .or::before,
  .or::after {
    content: "";
    flex: 1;
    height: var(--size-border);
    background: var(--color-divider);
  }
</style>
