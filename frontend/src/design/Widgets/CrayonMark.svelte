<script lang="ts">
  let { name = "crayon.email", size = "medium" }: {
    /** 로고 옆에 쓰는 이름. 첫 마침표는 크레용 색으로 칠한다. */
    name?: string;
    size?: "medium" | "large";
  } = $props();
  const dot = $derived(name.indexOf("."));
</script>

<!-- 앱 아이콘(탭 아이콘과 같은 크레용 그림)과 이름. 그림은 꾸밈이라 읽지 않는다. -->
<span class="CrayonMark {size}">
  <img class="crayon" src="/assets/crayon-180.png" alt="" aria-hidden="true">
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
    object-fit: contain;
  }
  .large .crayon { width: var(--space-xxl); height: var(--space-xxl); }
  /* 그림은 검은 선이다. 어두운 화면에서는 탭 아이콘(crayon-dark)처럼 흰 선으로 뒤집는다. */
  :global(:root[data-theme="dark"]) .crayon { filter: invert(1); }
  @media (prefers-color-scheme: dark) {
    :global(:root:not([data-theme="light"])) .crayon { filter: invert(1); }
  }
  .name { min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .dot { color: var(--color-brand); }
</style>
