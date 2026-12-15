<script lang="ts">
  import DesignMessage from "../design/DesignMessage.svelte";
  import Button from "../design/DesignButton.svelte";
  import Field from "../design/DesignTextField.svelte";
  import { api, type Page } from "../services/api";
  import type { Domain } from "../services/domain-directory";

  let { t, disabled, selectDomain }: {
    t: (key: string) => string;
    disabled: boolean;
    selectDomain: (domain: Domain) => void;
  } = $props();
  let query = $state("");
  let directory = $state<Promise<Domain[]> | null>(null);
  const term = $derived(query.trim().toLowerCase());

  async function readDomains() {
    const result: Domain[] = [];
    let after: number | null = null;
    do {
      const page: Page<Domain> = await api("domains?limit=200" + (after === null ? "" : "&after=" + after));
      result.push(...page.items);
      after = page.next;
    } while (after !== null);
    return result;
  }

  function choose(item: Domain) {
    query = "";
    selectDomain(item);
  }
</script>

<div oninput={() => directory ??= readDomains()}>
  <Field type="search" leadingIcon="search" label={t("searchDomains")}
    bind:value={query} {disabled} required={false}/>
  {#if term && directory}
    {#await directory}
      <span role="status">{t("loading")}</span>
    {:then items}
      <ul class="matches" aria-label={t("searchDomains")}>
        {#each items.filter(item => item.name.toLowerCase().includes(term)) as item (item.id)}
          <li><Button variant="plain" {disabled} onclick={() => choose(item)}>{item.name}</Button></li>
        {:else}
          <li role="status">{t("noMatchingDomains")}</li>
        {/each}
      </ul>
    {:catch}
      <div><DesignMessage error text={t("network")}/> <Button variant="plain" onclick={() => directory = readDomains()}>{t("retry")}</Button></div>
    {/await}
  {/if}
</div>

<style>
  .matches {
    list-style: none;
    margin: 0;
    padding: 0;
    max-height: calc(var(--space-xxxl) * 5);
    overflow: auto;
  }
</style>
