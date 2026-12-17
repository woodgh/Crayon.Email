<script lang="ts">
  let { label }: { label: string } = $props();
</script>

<div class="loading" role="status">
  <span class="track" aria-hidden="true"></span>
  <span>{label}</span>
</div>

<style>
  .loading {
    position: absolute;
    inset: 0;
    display: grid;
    place-content: center;
    justify-items: center;
    gap: var(--space-sm);
    pointer-events: none;
    color: var(--color-text-secondary);
  }
  .track {
    width: calc(var(--space-xxxl) * 3);
    height: var(--space-xs);
    border-radius: var(--radius-full);
    overflow: hidden;
    background: var(--color-divider);
  }
  .track::after {
    content: "";
    display: block;
    width: 33.333%;
    height: 100%;
    border-radius: inherit;
    background: var(--color-primary);
    animation: travel 1s ease-in-out infinite alternate;
  }
  @keyframes travel { to { transform: translateX(200%); } }
  @media (prefers-reduced-motion: reduce) {
    .track::after { animation: none; margin-inline: auto; }
  }
</style>
