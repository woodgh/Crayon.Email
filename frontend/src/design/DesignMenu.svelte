<script lang="ts">
  import { onMount } from "svelte";
  import type {Snippet} from "svelte";
  import Icon, { type IconName } from "./DesignIcon.svelte";
  let {
    options,
    optionIcon,
    iconGrid = false,
    selected,
    choose,
    close,
    label,
    size = "medium",
    align = "end",
    action,
  }: {
    iconGrid?: boolean;
    optionIcon?: Snippet<[{value:string;name:string}]>;
    options: { value: string; name: string; icon?: IconName; dividerAfter?: boolean }[];
    selected: string;
    choose: (s: string) => void;
    close: () => void;
    label: string;
    size?: "small" | "medium" | "large";
    /** 버튼 기준 가로 정렬: end(오른쪽 끝), start(왼쪽 끝), center(가운데). */
    align?: "end" | "start" | "center";
    /** 목록 맨 끝에 구분선과 함께 두는 동작(예: 도메인 추가). 고르는 값이 아니다. */
    action?: { label: string; icon: IconName; run: () => void };
  } = $props();
  let menu: HTMLDivElement;
  let above = $state(false),
    overflow = $state<"start" | "end" | null>(null);
  const resolvedAlign = $derived(overflow ?? align);
  onMount(() => {
    // 자리 잡기(auto): 아래 공간이 모자라면 위로, 창 끝을 넘으면 안쪽으로 맞춘다.
    const anchor = menu.parentElement;
    const selectedButton = () => menu.querySelector<HTMLButtonElement>('[aria-checked="true"]') ?? menu.querySelector("button");
    if (anchor?.closest("dialog[open]") && typeof menu.showPopover === "function") {
      menu.popover = "manual";
      menu.showPopover();
      const position = () => {
        const rect = anchor.getBoundingClientRect();
        const gap = parseFloat(getComputedStyle(menu).marginTop) || 0;
        const width = menu.offsetWidth;
        const left = align === "start" ? rect.left : align === "center"
          ? rect.left + (rect.width - width) / 2 : rect.right - width;
        const below = innerHeight - rect.bottom - gap;
        const above = rect.top - gap;
        const placeAbove = below < menu.scrollHeight && above > below;
        menu.style.setProperty("--available-height", Math.max(0, placeAbove ? above : below) + "px");
        menu.style.left = Math.max(0, Math.min(left, innerWidth - width)) + "px";
        menu.style.top = (placeAbove ? rect.top - menu.offsetHeight - 2 * gap : rect.bottom) + "px";
      };
      position();
      selectedButton()?.focus({preventScroll: true});
      window.addEventListener("resize", position);
      window.addEventListener("scroll", position, true);
      return () => {
        window.removeEventListener("resize", position);
        window.removeEventListener("scroll", position, true);
      };
    }
    const box = menu.getBoundingClientRect(),
      button = menu.parentElement?.getBoundingClientRect();
    if (button && box.bottom > innerHeight && button.top - box.height > innerHeight - box.bottom) above = true;
    if (box.left < 0) overflow = "start";
    else if (box.right > innerWidth) overflow = "end";
    selectedButton()?.focus();
  });
  function keys(e: KeyboardEvent) {
    const buttons = Array.from(menu.querySelectorAll("button")),
      i = buttons.indexOf(document.activeElement as HTMLButtonElement);
    if (e.key === "Escape") {
      e.preventDefault();
      close();
      return;
    }
    // 끝에서 멈춘다(돌아가지 않는다).
    const stride = iconGrid ? 4 : 1;
    const n =
      e.key === "Home"
        ? 0
        : e.key === "End"
          ? buttons.length - 1
          : e.key === "ArrowDown"
            ? Math.min(i + stride, buttons.length - 1)
            : e.key === "ArrowUp"
              ? Math.max(i - stride, 0)
              : iconGrid && e.key === "ArrowRight" ? Math.min(i + 1, buttons.length - 1)
              : iconGrid && e.key === "ArrowLeft" ? Math.max(i - 1, 0) : -1;
    if (n >= 0) {
      e.preventDefault();
      buttons[n].focus();
    }
  }
</script>

<div
  class="DesignMenu {size}"
  class:iconGrid
  class:above
  class:start={resolvedAlign === "start"}
  class:center={resolvedAlign === "center"}
  role="menu"
  tabindex="-1"
  aria-label={label}
  bind:this={menu}
  onkeydown={keys}
>
  {#each options as option (option.value)}<button
      type="button"
      role="menuitemradio"
      aria-label={iconGrid ? option.name : undefined}
      title={iconGrid ? option.name : undefined}
      aria-checked={option.value === selected}
      onclick={() => choose(option.value)}
    >
      {#if optionIcon}{@render optionIcon(option)}{:else if option.icon}<Icon name={option.icon}/>{/if}
      {#if !iconGrid}<span class="text">{option.name}</span>
      <span class="check" aria-hidden="true">{#if option.value === selected}<Icon name="check" />{/if}</span>{/if}
    </button>{#if option.dividerAfter}<div class="separator" role="separator"></div>{/if}{/each}
  {#if action}<div class="separator" role="separator"></div><button type="button" role="menuitem" class="action" onclick={action.run}>
      <Icon name={action.icon} />
      <span class="text">{action.label}</span>
    </button>{/if}
</div>

<style>
  .DesignMenu {
    position: absolute;
    z-index: 2;
    inset-inline-end: 0;
    top: calc(100% + var(--menu-offset));
    display: grid;
    gap: var(--space-xs);
    min-width: var(--dropdown-min-width, max(100%, var(--menu-min-width)));
    max-width: calc(var(--space-xxxl) * 6);
    max-height: calc(var(--menu-medium-height) * var(--menu-max-visible-items) + var(--menu-padding) * 2);
    overflow-y: auto;
    padding: var(--menu-padding);
    border: var(--size-rim) solid transparent;
    border-radius: var(--hand-radius-card);
    background: var(--glass-fill);
    color: var(--menu-foreground);
    box-shadow: var(--glass-shadow), var(--menu-shadow);
    animation: open var(--motion-fast) var(--easing-standard);
  }
  .DesignMenu:popover-open {
    position: fixed;
    inset: auto;
    translate: none;
    margin: var(--menu-offset) 0 0;
    min-width: min(var(--menu-min-width), 100vw);
    max-width: 100vw;
    max-height: min(var(--available-height, 100vh), calc(var(--menu-medium-height) * var(--menu-max-visible-items) + var(--menu-padding) * 2));
  }
  .separator {
    height: var(--size-border);
    margin-inline: calc(var(--menu-padding) * -1);
    background: var(--color-divider);
  }
  .action {
    color: var(--color-text-secondary);
  }
  .above {
    top: auto;
    bottom: calc(100% + var(--menu-offset));
  }
  .start {
    inset-inline-end: auto;
    inset-inline-start: 0;
  }
  .center {
    inset-inline-end: auto;
    inset-inline-start: 50%;
    translate: -50% 0;
  }
  .small {
    --item-height: var(--menu-small-height);
    --item-padding-x: var(--menu-small-padding-x);
    --item-gap: var(--menu-small-gap);
    --item-text-size: var(--menu-small-text-size);
    --item-text-line: var(--menu-small-text-line);
  }
  .medium {
    --item-height: var(--menu-medium-height);
    --item-padding-x: var(--menu-medium-padding-x);
    --item-gap: var(--menu-medium-gap);
    --item-text-size: var(--menu-medium-text-size);
    --item-text-line: var(--menu-medium-text-line);
  }
  .large {
    --item-height: var(--menu-large-height);
    --item-padding-x: var(--menu-large-padding-x);
    --item-gap: var(--menu-large-gap);
    --item-text-size: var(--menu-large-text-size);
    --item-text-line: var(--menu-large-text-line);
  }
  button {
    display: flex;
    align-items: center;
    gap: var(--item-gap);
    min-height: var(--item-height);
    justify-content: flex-start;
    padding: 0 var(--item-padding-x);
    border: 0;
    border-radius: calc(var(--menu-radius) - var(--menu-padding));
    background: transparent;
    color: inherit;
    font: inherit;
    font-size: var(--item-text-size);
    line-height: var(--item-text-line);
    text-align: start;
    white-space: nowrap;
    cursor: pointer;
  }
  button:hover,
  button:focus-visible {
    background: var(--menu-highlight-background);
    color: var(--menu-highlight-foreground);
  }
  button:focus-visible {
    outline-offset: calc(var(--size-focus-ring) * -1);
  }
  .DesignMenu.iconGrid {
    width: max-content;
    min-width: 0;
    grid-template-columns: repeat(4, var(--size-hit-touch));
  }
  .iconGrid button {
    padding: 0;
    justify-content: center;
    min-height: var(--size-hit-touch);
  }
  .iconGrid button[aria-checked="true"] {
    background: var(--color-selected);
    color: var(--color-on-selected);
    box-shadow: inset 0 0 0 var(--size-border) currentColor;
  }
  .check {
    display: inline-flex;
    flex: none;
    width: var(--size-icon);
    color: var(--color-success);
  }
  .text {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  @keyframes open {
    from {
      opacity: 0;
      transform: translateY(calc(var(--space-xs) * -1));
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .DesignMenu {
      animation: none;
    }
  }
</style>
