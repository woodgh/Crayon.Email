<script lang="ts">
  let { name = "Crayon Email", size = "medium", showMobileIcon = false }: {
    /** 로고 옆에 쓰는 이름. */
    name?: string;
    showMobileIcon?: boolean;
    size?: "medium" | "large";
  } = $props();
</script>

<!-- 앱 아이콘(탭 아이콘과 같은 크레용 그림)과 이름. 그림은 꾸밈이라 읽지 않는다. -->
<span class="CrayonMark {size}" class:showMobileIcon>
  <img class="crayon" src="/assets/crayon-180.png" alt="" aria-hidden="true">
  {#if name}<span class="name">{name}</span>{/if}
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
  @media (max-width: 600px) {
    .CrayonMark:not(.showMobileIcon) .crayon { display: none; }
  }
</style>
