<script lang="ts">
  let { expanded, label, onclick }: { expanded: boolean; label: string; onclick: () => void } = $props();
</script>

<button type="button" aria-label={label} title={label} aria-controls="sidebar" aria-expanded={expanded} {onclick}>
  <svg viewBox="0 0 40 26" aria-hidden="true">
    <path class="body" d="M36.5 22.5H8.5Q3.5 22.5 3.5 17.5V6.5H36.5L29.5 14.5Z"/>
    <path class="fold" d="M3.5 6.5V5.5Q3.5 2 7 2H9.5V6.5Z"/>
  </svg>
</button>

<style>
  button { display: grid; place-items: center; inline-size: var(--space-xxxl); block-size: var(--size-hit-touch); border: 0; padding: 0; background: transparent; cursor: pointer; }
  svg { width: 100%; stroke-linejoin: round; }
  button[aria-expanded="false"] svg { translate: -50% 0; }
  .body { fill: var(--color-text-secondary); stroke: var(--color-text-secondary); stroke-width: 2.4; }
  .fold { fill: var(--color-border-strong); stroke: var(--color-border-strong); stroke-width: 1.2; }
  @media (prefers-reduced-motion: no-preference) {
    svg { transition: transform var(--motion-fast) var(--easing-standard); }
    button:hover svg { transform: translateX(var(--space-xs)); }
  }
</style>
