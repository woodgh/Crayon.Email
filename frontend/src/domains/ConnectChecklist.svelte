<script lang="ts">
  import Icon from "../design/DesignIcon.svelte";
  type CheckState = "done" | "checking" | "waiting";
  /** 연결 상태 목록: 값 없이 항목 이름과 상태(대기 · 확인 중 · 확인됨)만 보인다. */
  let {items, t}: {items: {label: string; state: CheckState}[]; t: (key: string) => string} = $props();
  const overall = $derived(items.length > 0 && items.every(item => item.state === "done") ? "done"
    : items.some(item => item.state === "checking") ? "checking" : "waiting");
</script>

<section class="ConnectChecklist" aria-live="polite">
  <div class="head">
    <strong>{t("connectStatus")}</strong>
    <span class={overall}>{t("connectOverall_" + overall)}</span>
  </div>
  <ul>
    {#each items as item}
      <li>
        <span class="dot {item.state}" aria-hidden="true">{#if item.state === "done"}<Icon name="check"/>{:else if item.state === "checking"}…{/if}</span>
        <span class="label">{t(item.label)}</span>
        <span class="state {item.state}">{t("connectItem_" + item.state)}</span>
      </li>
    {/each}
  </ul>
</section>

<style>
  .ConnectChecklist {
    display: grid;
    gap: var(--space-md);
    padding-top: var(--space-lg);
    border-top: var(--size-rim) dashed var(--color-border);
  }
  .head { display: flex; align-items: center; justify-content: space-between; gap: var(--space-sm); }
  strong, .head span, .state {
    font-family: var(--font-hand);
    font-weight: var(--text-body-bold-weight);
    font-size: var(--text-title-size);
    line-height: var(--text-title-line);
  }
  strong { font-size: var(--text-headline-size); line-height: var(--text-headline-line); }
  ul { display: grid; gap: var(--space-md); margin: 0; padding: 0; list-style: none; }
  li { display: flex; align-items: center; gap: var(--space-md); }
  .label { flex: 1; }
  .dot {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: var(--space-xl);
    height: var(--space-xl);
    border: var(--size-rim) solid var(--color-border-strong);
    border-radius: var(--radius-full);
    background: var(--color-background);
  }
  .dot.done { background: var(--color-crayon-green); }
  .dot.checking { background: var(--color-crayon-yellow); }
  .done:not(.dot) { color: var(--color-crayon-green-ink); }
</style>
