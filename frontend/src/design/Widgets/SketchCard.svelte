<script lang="ts">
  import type { Snippet } from "svelte";
  let { tone = "paper", tilt = "none", strong = false, children }: {
    /** 크레용으로 칠한 바탕색. */
    tone?: "paper" | "white" | "blue" | "yellow" | "green" | "coral" | "lavender";
    /** 손으로 붙인 듯 살짝 기울인다. 동작 줄이기 설정이면 기울이지 않는다. */
    tilt?: "none" | "left" | "right";
    /** 테두리를 한 단계 굵게 그린다(강조할 카드 하나에만). */
    strong?: boolean;
    children: Snippet;
  } = $props();
</script>

<!-- 크레용 선으로 그린 틀. 거친 선 효과는 뒤의 틀에만 씌워 글자는 또렷하다. -->
<div class="SketchCard {tone} tilt-{tilt}" class:strong>
  <span class="frame" aria-hidden="true"></span>
  <div class="content">{@render children()}</div>
</div>

<style>
  .SketchCard {
    position: relative;
    isolation: isolate;
    min-width: 0;
    padding: var(--space-xl);
    color: var(--color-text);
  }
  .frame {
    position: absolute;
    inset: 0;
    z-index: -1;
    border: var(--size-rim) solid var(--color-border-strong);
    border-radius: var(--hand-radius-card);
    background: var(--sketch-fill, var(--color-surface-raised));
    filter: url(#crayon-wax);
  }
  .strong .frame { border-width: calc(var(--size-rim) + var(--size-border)); }
  .content { display: grid; gap: var(--space-md); min-width: 0; }
  .paper { --sketch-fill: var(--color-background); }
  .white { --sketch-fill: var(--color-surface-raised); }
  .blue { --sketch-fill: var(--color-crayon-blue-soft); }
  .yellow { --sketch-fill: var(--color-crayon-yellow-soft); }
  .green { --sketch-fill: var(--color-crayon-green-soft); }
  .coral { --sketch-fill: var(--color-crayon-coral-soft); }
  .lavender { --sketch-fill: var(--color-crayon-lavender-soft); }
  .tilt-left { transform: rotate(-1deg); }
  .tilt-right { transform: rotate(1deg); }
  @media (prefers-reduced-motion: reduce) {
    .tilt-left, .tilt-right { transform: none; }
  }
  @media (max-width: 600px) {
    .SketchCard { padding: var(--space-lg); }
  }
</style>
