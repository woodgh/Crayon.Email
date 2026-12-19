<script lang="ts">
  import ResizeHandle from "./ResizeHandle.svelte";
  import CrayonMark from "./CrayonMark.svelte";
  import { onMount, type Snippet } from "svelte";
  import SidebarBookmark from "./SidebarBookmark.svelte";
  import NavList, { type NavItem as Item } from "../DesignNavList.svelte";
  let {
    brand,
    leading = [],
    itemsHeading,
    items,
    actions,
    current,
    label,
    actionsLabel,
    collapseLabel,
    closeLabel,
    disabled = false,
    open = $bindable(true),
    scope,
    afterItems,
    select,
  }: {
    /** 맨 위에 두는 앱 이름. 비우면 이름과 접기 단추 줄을 두지 않는다(위 막대가 그 일을 맡을 때). */
    brand?: string;
    /** 범위 선택(scope)보다 위에 두는 메뉴(대시보드 등). */
    leading?: Item[];
    itemsHeading?: string;
    /** 화면 이동 메뉴. */
    items: Item[];
    /** 아래 줄에 두는 계정·설정 동작. */
    actions: Item[];
    current: string | null;
    label: string;
    actionsLabel: string;
    /** 접기 단추의 이름과 좁은 화면 바깥 덮개의 닫기 이름. */
    collapseLabel: string;
    closeLabel: string;
    disabled?: boolean;
    /** 펼침 상태. 넓은 화면에서는 이 브라우저에 기억한다. */
    open?: boolean;
    /** 메뉴 위에 놓는 범위 선택(도메인 등). */
    scope?: Snippet;
    afterItems?: Snippet<[(id: string) => void]>;
    select: (id: string) => void;
  } = $props();
  let width = $state<number>();
  let measured = $state(0);
  let viewport = $state(0);
  const key = "rmail.sidebar";
  let compact = $state(false),
    ready = $state(false);

  function saved(): boolean {
    try {
      return localStorage.getItem(key) !== "closed";
    } catch {
      return true;
    }
  }
  onMount(() => {
    const width = getComputedStyle(document.documentElement).getPropertyValue("--breakpoint-regular").trim();
    const query = matchMedia(`(max-width: ${width || "600px"})`);
    const update = () => {
      compact = query.matches;
      open = compact ? false : saved();
    };
    update();
    ready = true;
    query.addEventListener("change", update);
    return () => query.removeEventListener("change", update);
  });
  // 넓은 화면에서 접고 편 상태만 기억한다. 좁은 화면은 늘 접힌 채로 시작한다.
  $effect(() => {
    if (!ready || compact) return;
    try {
      localStorage.setItem(key, open ? "open" : "closed");
    } catch {
      // 저장소를 못 쓰면 이 탭에서만 유지한다.
    }
  });
  function slideSidebar(node: HTMLElement) {
    const duration = compact && !matchMedia("(prefers-reduced-motion: reduce)").matches
      ? parseFloat(getComputedStyle(node).getPropertyValue("--motion-normal"))
      : 0;
    return {
      duration,
      easing: (t: number) => 1 - (1 - t) ** 3,
      css: (t: number) => `transform: translateX(${(t - 1) * 100}%)`
    };
  }
  function choose(id: string) {
    if (compact) open = false;
    select(id);
  }
</script>

<svelte:window bind:innerWidth={viewport}/>

{#if open}
  {#if compact}<button class="scrim" type="button" tabindex="-1" aria-label={closeLabel} onclick={() => (open = false)}></button>{/if}
  <aside transition:slideSidebar id="sidebar" class="SideBar" class:compact bind:offsetWidth={measured} style:--sidebar-width={width && !compact ? width + "px" : undefined}>
    {#if brand || compact}<div class="head" class:toggleOnly={!brand}>
      {#if brand}<span class="name"><CrayonMark name={brand} showMobileIcon /></span>{/if}
      <div class="bookmark"><SidebarBookmark expanded={true} label={collapseLabel} onclick={() => (open = false)}/></div>
    </div>{/if}
    <div class="sidebar-content">
    {#if leading.length}<NavList dense items={leading} {current} {label} {disabled} select={choose} />{/if}
    {#if scope}<div class="scope">{@render scope()}</div>{/if}
    <div class="main">
      {#if itemsHeading && items.length}<strong class="items-heading">{itemsHeading}</strong>{/if}
      <NavList dense {items} {current} {label} {disabled} select={choose} />
      {@render afterItems?.(choose)}
    </div>
    {#if actions.length}<div class="foot">
        <NavList dense items={actions} {current} label={actionsLabel} {disabled} kind="button" select={choose} />
      </div>{/if}
    </div>
    {#if !compact}<ResizeHandle edge {label} min={160} max={Math.min(480, Math.floor(viewport / 2))} step={16}
      value={measured} change={next => width = next}/>{/if}
  </aside>
{/if}

<style>
  .SideBar {
    position: relative;
    flex: none;
    display: flex;
    flex-direction: column;
    gap: var(--space-sm);
    width: var(--sidebar-width, calc(var(--space-xxxl) * 5 + var(--space-sm)));
    max-width: 50vw;
  }
  .sidebar-content {
    display: flex;
    flex-direction: column;
    flex: 1;
    gap: var(--space-sm);
    padding: var(--space-sm) var(--space-lg);
    overflow-y: auto;
    overscroll-behavior: contain;
  }
  .SideBar {
    background: var(--color-surface);
    border-inline-end: var(--size-rim) solid var(--color-border-strong);
  }
  .head {
    --button-plain-foreground: var(--color-text-secondary);
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    align-items: center;
    align-content: center;
    gap: var(--space-sm);
    min-height: var(--size-hit-touch);
  }
  .head.toggleOnly { display: flex; justify-content: flex-end; }
  .head { position: relative; }
  .bookmark { position: absolute; inset-inline-end: 0; top: 50%; transform: translate(50%, -50%); z-index: 1; }
  .name {
    color: var(--color-text);
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-family: var(--font-hand);
    font-size: var(--text-title-size);
    line-height: var(--text-body-bold-line);
    font-weight: var(--text-body-bold-weight);
  }
  .scope :global(.DesignDropdownButton),
  .scope :global(.DesignButton) {
    min-width: 0;
    max-width: 100%;
    width: 100%;
  }
  .items-heading { display: block; margin-block-end: var(--space-xs); color: var(--color-text-secondary); }
  .main {
    flex: 1;
  }
  .foot {
    padding-top: var(--space-xs);
  }
  .scrim {
    position: fixed;
    inset: 0;
    z-index: 19;
    padding: 0;
    border: 0;
    background: var(--color-overlay);
    cursor: pointer;
  }
  /* 좁은 화면에서는 본문 위에 왼쪽에서 밀려 나오는 판이다. */
  .compact {
    position: fixed;
    max-width: none;
    inset-block: 0;
    inset-inline-start: 0;
    z-index: 20;
    width: min(calc(100% - var(--space-xxxl)), calc(var(--space-xxxl) * 6));
    padding-top: env(safe-area-inset-top, 0px);
    box-shadow: var(--shadow-high);
  }
  .compact .head {
    flex: none;
    height: var(--app-header-height);
    padding-inline: var(--space-sm);
    border-bottom: var(--size-border) solid var(--color-divider);
  }
</style>
