<script lang="ts">
  let { name = "crayon.email", size = "medium" }: {
    /** 로고 옆에 쓰는 이름. 첫 마침표는 크레용 색으로 칠한다. */
    name?: string;
    size?: "medium" | "large";
  } = $props();
  const dot = $derived(name.indexOf("."));
</script>

<!-- 비스듬한 크레용 그림과 손글씨 이름. 그림은 꾸밈이라 읽지 않는다. -->
<span class="CrayonMark {size}">
  <svg class="crayon" aria-hidden="true" viewBox="0 0 40 40">
    <g transform="rotate(-38 20 20)">
      <rect class="body" x="14" y="4" width="12" height="25" rx="2"/>
      <path class="line" d="M14 10h12M14 22h12"/>
      <path class="tip" d="M14 29h12l-6 8z"/>
    </g>
  </svg>
  <span class="name">{#if dot < 0}{name}{:else}{name.slice(0, dot)}<span class="dot">.</span>{name.slice(dot + 1)}{/if}</span>
</span>

<style>
  .CrayonMark {
    display: inline-flex;
    align-items: center;
    gap: var(--space-sm);
    min-width: 0;
    color: var(--color-text);
    font-family: var(--font-hand);
    font-weight: var(--text-body-bold-weight);
    font-size: var(--text-title-size);
    line-height: var(--text-title-line);
  }
  .large { font-size: var(--text-headline-size); line-height: var(--text-headline-line); }
  .crayon {
    flex: none;
    width: var(--size-icon-large);
    height: var(--size-icon-large);
    filter: url(#crayon-wax);
  }
  .large .crayon { width: var(--space-xxl); height: var(--space-xxl); }
  .body { fill: var(--color-crayon-coral); }
  .tip { fill: var(--color-crayon-logo-tip); stroke-linejoin: round; }
  .body, .line, .tip { stroke: var(--color-border-strong); stroke-width: var(--size-rim); }
  .name { min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .dot { color: var(--color-brand); }
</style>
