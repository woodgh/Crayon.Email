<script lang="ts">
  import { untrack } from "svelte";
  import Badge from "../design/DesignBadge.svelte";
  import Button from "../design/DesignButton.svelte";
  import AccountTable from "./AccountTable.svelte";
  import { readAccounts, type Account, type DomainSummary } from "../services/domain-directory";

  /** 모든 도메인의 메일 계정을 도메인별로 묶어 보여 준다. 사이드바에서 '모든 도메인'을 고른 채 '메일 계정'을 열 때 쓴다. */
  let { domains, lang, t, busy, act, create, onDisabled }: {
    domains: DomainSummary[];
    lang: string;
    t: (key: string) => string;
    busy: boolean;
    act: (fn: () => Promise<void>) => Promise<void>;
    /** 그 도메인에 새 계정을 만드는 화면을 연다. */
    create: (domain: DomainSummary) => void;
    onDisabled?: () => Promise<void>;
  } = $props();

  type Group = { domain: DomainSummary; accounts: Account[]; next: number | null };
  let groups = $state<Group[]>([]);

  async function loadAll() {
    const pages = await Promise.all(domains.map((d) => readAccounts(d.id)));
    groups = domains.map((domain, i) => ({ domain, accounts: pages[i].items, next: pages[i].next }));
  }
  async function reload(group: Group) {
    const page = await readAccounts(group.domain.id);
    group.accounts = page.items;
    group.next = page.next;
  }
  async function more(group: Group) {
    const page = await readAccounts(group.domain.id, group.next);
    group.accounts = [...group.accounts, ...page.items];
    group.next = page.next;
  }
  // 도메인 목록이 바뀔 때만 다시 읽는다. act는 다른 작업이 진행 중이면 건너뛰므로 직접 부른다.
  $effect(() => {
    void domains;
    untrack(() => void loadAll().catch(() => {}));
  });
</script>

<div class="AllAccounts">
  {#each groups as group (group.domain.id)}
    <section aria-label={group.domain.name}>
      <header>
        <h2>{group.domain.name}</h2>
        <Badge>{group.accounts.length}{group.next === null ? "" : "+"}</Badge>
        <span class="spacer"></span>
        <Button variant="plain" size="small" icon="plus" disabled={busy} onclick={() => create(group.domain)}>{t("accountStep")}</Button>
      </header>
      <AccountTable {lang} bind:accounts={group.accounts} {t} {busy} {act} {onDisabled} refresh={() => reload(group)}/>
      {#if group.next !== null}
        <div><Button variant="secondary" size="small" disabled={busy} onclick={() => act(() => more(group))}>{t("loadMore")}</Button></div>
      {/if}
    </section>
  {/each}
</div>

<style>
  .AllAccounts {
    display: grid;
    gap: var(--space-xl);
  }
  section {
    display: grid;
    gap: var(--space-sm);
  }
  header {
    display: flex;
    align-items: center;
    gap: var(--space-sm);
    border-bottom: var(--size-border) solid var(--color-divider);
    padding-bottom: var(--space-sm);
  }
  h2 {
    margin: 0;
    font-size: var(--text-headline-size);
    line-height: var(--text-headline-line);
    font-weight: var(--text-headline-weight);
  }
  .spacer {
    flex: 1;
  }
</style>
