<script lang="ts">
  import Button from "../DesignButton.svelte";
  /** 목록 아래 쪽 넘김. 전체 쪽 수를 모르는 목록(다음 쪽 유무만 아는 목록)에 쓴다. */
  let {
    page,
    hasPrevious,
    hasNext,
    previous,
    next,
    previousLabel,
    nextLabel,
    label,
    lang,
    disabled = false,
  }: {
    /** 지금 쪽 번호(1부터). */
    page: number;
    hasPrevious: boolean;
    hasNext: boolean;
    previous: () => void;
    next: () => void;
    previousLabel: string;
    nextLabel: string;
    /** 묶음 이름(스크린 리더). */
    label: string;
    lang: string;
    disabled?: boolean;
  } = $props();
</script>

<nav class="Pagination" aria-label={label}>
  <Button size="small" variant="plain" icon="chevronLeft" label={previousLabel} disabled={disabled || !hasPrevious} onclick={previous} />
  <span class="page" aria-current="page">{page.toLocaleString(lang)}</span>
  <Button size="small" variant="plain" icon="chevronRight" label={nextLabel} disabled={disabled || !hasNext} onclick={next} />
</nav>

<style>
  .Pagination {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: var(--space-xs);
  }
  .page {
    min-width: var(--size-control);
    text-align: center;
    font-variant-numeric: tabular-nums;
    color: var(--color-text);
  }
</style>
