<script lang="ts">
  import type { Snippet } from "svelte";
  import Icon, { type IconName } from "../DesignIcon.svelte";
  /** 메일 목록 한 줄. 모든 폴더가 같은 모양(아이콘 · 두 줄 글 · 오른쪽 시각 · 열기 화살표)을 쓴다. */
  let {
    icon,
    primary,
    secondary,
    time,
    datetime,
    onclick,
    avatar,
    unread = false,
    children,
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
    /** 있으면 아이콘 대신 이 이름의 첫 글자를 크레용 동그라미로 그린다(보낸 사람 등). */
    avatar?: string;
    /** 읽지 않은 메일: 글을 굵게 쓴다. */
    unread?: boolean;
    children?: Snippet;
  } = $props();
  const tones = ["blue", "green", "yellow", "coral", "lavender"];
  const initial = $derived((avatar?.trim()[0] ?? "?").toUpperCase());
  const tone = $derived(tones[[...(avatar ?? "")].reduce((sum, c) => sum + c.codePointAt(0)!, 0) % tones.length]);
</script>

{#snippet body()}
  {#if avatar}<span class="avatar {tone}" aria-hidden="true">{initial}</span>{:else}<span class="mark"><Icon name={icon} /></span>{/if}
  <span class="text" class:unread class:person={!!avatar}>
    <strong>{primary}</strong>
    <span class="secondary">{secondary}</span>
    {@render children?.()}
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
    padding: var(--space-xs) var(--space-sm);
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
  .avatar {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: var(--space-xxl);
    height: var(--space-xxl);
    border: var(--size-rim) solid var(--color-border-strong);
    border-radius: var(--radius-full);
    font-family: var(--font-hand);
    font-weight: var(--text-body-bold-weight);
    font-size: var(--text-title-size);
  }
  .avatar.blue { background: var(--color-crayon-blue); }
  .avatar.green { background: var(--color-crayon-green); }
  .avatar.yellow { background: var(--color-crayon-yellow); }
  .avatar.coral { background: var(--color-crayon-coral); }
  .avatar.lavender { background: var(--color-crayon-lavender); }
  /* 보낸 사람 줄: 읽은 메일은 보통 굵기, 제목은 본문 크기로 쓴다. */
  .person:not(.unread) strong { font-weight: var(--text-body-weight); }
  .person .secondary { color: var(--color-text); font-size: var(--text-body-size); line-height: var(--text-body-line); }
  .unread .secondary { font-weight: var(--text-body-bold-weight); }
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
    .avatar,
    .open {
      display: none;
    }
  }
</style>
