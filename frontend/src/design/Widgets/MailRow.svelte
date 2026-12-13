<script lang="ts">
  import Icon, { type IconName } from "../DesignIcon.svelte";
  /** 메일 목록 한 줄. 모든 폴더가 같은 모양(아이콘 · 두 줄 글 · 오른쪽 시각 · 열기 화살표)을 쓴다. */
  let {
    icon,
    primary,
    secondary,
    time,
    datetime,
    onclick,
  }: {
    icon: IconName;
    /** 굵은 첫 줄(주소 등). */
    primary: string;
    /** 흐린 둘째 줄(크기, 보낸 사람, 상태 등). */
    secondary: string;
    /** 오른쪽에 보일 시각 글. */
    time: string;
    /** time의 기계용 값(ISO 8601). */
    datetime: string;
    /** 있으면 줄 전체가 단추가 되고 오른쪽에 열기 화살표가 붙는다. */
    onclick?: () => void;
  } = $props();
</script>

{#snippet body()}
  <span class="mark"><Icon name={icon} /></span>
  <span class="text">
    <strong>{primary}</strong>
    <span class="secondary">{secondary}</span>
  </span>
  <time {datetime}>{time}</time>
  <span class="open">{#if onclick}<Icon name="chevronRight" />{/if}</span>
{/snippet}

{#if onclick}<button type="button" class="MailRow" {onclick}>{@render body()}</button>
{:else}<div class="MailRow">{@render body()}</div>{/if}

<style>
  .MailRow {
    width: 100%;
    box-sizing: border-box;
    display: grid;
    grid-template-columns: auto minmax(0, 1fr) auto var(--size-icon);
    align-items: center;
    gap: var(--space-md);
    min-height: var(--size-hit-touch);
    padding: var(--space-sm) var(--space-sm);
    border: 0;
    border-radius: var(--radius-sm);
    background: transparent;
    color: var(--color-text);
    font: inherit;
    text-align: start;
  }
  button.MailRow {
    cursor: pointer;
  }
  button.MailRow:hover,
  button.MailRow:focus-visible {
    background: var(--color-selected);
  }
  .mark {
    display: grid;
    place-items: center;
    color: var(--color-text-secondary);
  }
  .text {
    display: grid;
    gap: var(--space-xs);
    min-width: 0;
  }
  .text > * {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .secondary,
  time {
    color: var(--color-text-secondary);
    font-size: var(--text-caption-size);
    line-height: var(--text-caption-line);
  }
  time {
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
  }
  .open {
    display: grid;
    place-items: center;
    color: var(--color-text-secondary);
  }
  @media (max-width: 600px) {
    .MailRow {
      grid-template-columns: minmax(0, 1fr) auto;
    }
    .mark,
    .open {
      display: none;
    }
  }
</style>
