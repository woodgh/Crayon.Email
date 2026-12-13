<script lang="ts">
  import { onMount } from "svelte";
  import { api } from "../services/api";
  /**
   * 서버 전체 가입 허용 스위치. 켜면 로그인 화면에 가입 단추가 나오고, 가입한 사람은
   * 자기 도메인을 추가해 관리한다. 처음에는 꺼져 있다. 서버 관리자만 쓴다.
   */
  let { t, busy, act }: {
    t: (key: string) => string;
    busy: boolean;
    act: (fn: () => Promise<void>) => Promise<void>;
  } = $props();
  let open = $state<boolean | null>(null);
  onMount(() => void act(async () => {
    open = (await api<{ open: boolean }>("signup")).open;
  }));
  async function change(next: boolean) {
    await api("system/signup", "PUT", { open: next });
    open = next;
  }
</script>

<section class="SignupSetting">
  <h2>{t("signUp")}</h2>
  <label><input type="checkbox" checked={!!open} disabled={busy || open === null}
      onchange={(e) => { const box = e.currentTarget; const next = box.checked; box.checked = !!open; void act(() => change(next)); }}/>
    <span><strong>{t("signupAllowed")}</strong><small>{t("signupAllowedHelp")}</small></span></label>
</section>

<style>
  .SignupSetting {
    display: grid;
    gap: var(--space-md);
  }
  h2 {
    margin: 0;
  }
  label {
    display: flex;
    align-items: flex-start;
    gap: var(--space-sm);
  }
  label > span {
    display: grid;
    gap: var(--space-xs);
  }
  small {
    color: var(--color-text-secondary);
    font-size: var(--text-caption-size);
  }
</style>
