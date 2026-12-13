<script lang="ts">
  import { onMount, type Snippet } from "svelte";
  import Button from "../DesignButton.svelte";
  import NavList, { type NavItem as Item } from "../DesignNavList.svelte";
  let {
    brand,
    leading = [],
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
    select,
  }: {
    brand: string;
    /** 범위 선택(scope)보다 위에 두는 메뉴(대시보드 등). */
    leading?: Item[];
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
    select: (id: string) => void;
  } = $props();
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
  function choose(id: string) {
    if (compact) open = false;
    select(id);
  }
</script>

{#if open}
  {#if compact}<button class="scrim" type="button" tabindex="-1" aria-label={closeLabel} onclick={() => (open = false)}></button>{/if}
  <aside id="sidebar" class="SideBar" class:compact>
    <div class="head">
      <Button
        variant="plain"
        size="small"
        icon="sidebar"
        label={collapseLabel}
        expanded={true}
        --button-plain-foreground="var(--color-text-secondary)"
        onclick={() => (open = false)}
      />
      <span class="name">{brand}</span>
    </div>
    {#if leading.length}<NavList dense items={leading} {current} {label} {disabled} select={choose} />{/if}
    {#if scope}<div class="scope">{@render scope()}</div>{/if}
    <div class="main">
      <NavList dense {items} {current} {label} {disabled} select={choose} />
    </div>
    {#if actions.length}<div class="foot">
        <NavList dense items={actions} {current} label={actionsLabel} {disabled} kind="button" select={choose} />
      </div>{/if}
  </aside>
{/if}

<style>
  .SideBar {
    flex: none;
    display: flex;
    flex-direction: column;
    gap: var(--space-sm);
    width: calc(var(--space-xxxl) * 5 + var(--space-sm));
    padding: var(--space-sm);
    overflow-y: auto;
    overscroll-behavior: contain;
    background: var(--color-surface);
    border-inline-end: var(--size-border) solid var(--color-divider);
  }
  .SideBar :global(.item > .DesignIcon) {
    --sidebar-icon: var(--color-primary);
    color: var(--sidebar-icon);
    color: light-dark(
      hsl(from var(--sidebar-icon) h max(s, 72) min(l, 36)),
      hsl(from var(--sidebar-icon) h max(s, 85) clamp(62, l, 72))
    );
  }
  .SideBar :global(.item > :is([data-icon="dns"], [data-icon="send"], [data-icon="backups"], [data-icon="compose"])) {
    --sidebar-icon: var(--color-leaf-ink);
  }
  .SideBar :global(.item > :is([data-icon="accounts"], [data-icon="security"], [data-icon="settings"], [data-icon="applications"], [data-icon="monitor"])) {
    --sidebar-icon: var(--color-plum-ink);
  }
  .SideBar :global(.item > :is([data-icon="queue"], [data-icon="rules"], [data-icon="clock"])) {
    --sidebar-icon: var(--color-warning);
  }
  .SideBar :global(.item > :is([data-icon="audit"], [data-icon="signOut"], [data-icon="trash"])) {
    --sidebar-icon: var(--color-pink-ink);
  }
  /* 접기 단추는 머리글 맨 앞이다. 접힌 뒤 본문 왼쪽 위의 펼치기 단추(.topbar)와 같은 자리에 오게 한다. */
  .head {
    display: flex;
    align-items: center;
    gap: var(--space-sm);
    min-height: var(--size-hit-touch);
  }
  .name {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-size: var(--text-body-bold-size);
    line-height: var(--text-body-bold-line);
    font-weight: var(--text-body-bold-weight);
  }
  .scope > :global(.DesignButton) {
    width: 100%;
  }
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
    inset-block: 0;
    inset-inline-start: 0;
    z-index: 20;
    width: min(calc(100% - var(--space-xxxl)), calc(var(--space-xxxl) * 6));
    padding-top: calc(var(--space-sm) + env(safe-area-inset-top, 0px));
    box-shadow: var(--shadow-high);
    animation: slide var(--motion-normal) var(--easing-enter);
  }
  @keyframes slide {
    from {
      transform: translateX(-100%);
    }
  }
</style>
