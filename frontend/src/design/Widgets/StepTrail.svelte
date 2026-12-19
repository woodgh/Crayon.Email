<script lang="ts">
  let { steps, current, label }: {
    /** 단계 이름(이미 번역된 글). */
    steps: string[];
    /** 지금 단계(0부터). */
    current: number;
    /** 스크린 리더에 읽을 목록 이름. */
    label: string;
  } = $props();
</script>

<!-- 여러 단계 흐름의 위치 표시: 끝난 단계는 녹색, 지금 단계는 노란 크레용으로 칠한다. -->
<ol class="StepTrail" aria-label={label}>
  {#each steps as step, index}
    <li aria-label={step} class:done={index < current} class:current={index === current} aria-current={index === current ? "step" : undefined}>
      <span class="number" aria-hidden="true">{index + 1}</span>
      <span class="step-name">{step}</span>
    </li>
  {/each}
</ol>

<style>
  .StepTrail {
    display: flex;
    overflow-x: auto;
    min-width: 0;
    white-space: nowrap;
    align-items: center;
    justify-content: safe center;
    gap: var(--space-sm) var(--space-lg);
    margin: 0;
    padding: 0;
    list-style: none;
    font-family: var(--font-hand);
    font-weight: var(--text-body-bold-weight);
    font-size: var(--text-title-size);
    line-height: var(--text-title-line);
    color: var(--color-text-secondary);
  }
  li { flex: none; display: inline-flex; align-items: center; gap: var(--space-sm); }
  .number {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: var(--space-xl);
    height: var(--space-xl);
    border: var(--size-rim) solid currentColor;
    border-radius: var(--radius-full);
    font-size: var(--text-body-size);
  }
  .current { color: var(--color-text); }
  .current .number { background: var(--color-crayon-yellow); border-color: var(--color-border-strong); }
  .done { color: var(--color-crayon-green-ink); }
  .done .number { background: var(--color-crayon-green-soft); }
  @media (max-width: 600px) {
    li:not(.current) .step-name { display: none; }
    .StepTrail { gap: var(--space-sm); font-size: var(--text-body-size); }
  }
</style>
