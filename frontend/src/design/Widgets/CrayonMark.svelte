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
  <span class="crayon" aria-hidden="true"></span>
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
    background-color: currentColor;
    mask: url("/assets/crayon-180.png") center / contain no-repeat;
  }
  .large .crayon { width: var(--space-xxl); height: var(--space-xxl); }
  .name { min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  @media (max-width: 600px) {
    .CrayonMark:not(.showMobileIcon) .crayon { display: none; }
  }
</style>
