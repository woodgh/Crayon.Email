<script lang="ts">
  import { onMount } from "svelte";
  import { readAccounts, type Account } from "../services/domain-directory";
  import { ApiError } from "../services/api";
  import Dropdown from "../design/DesignDropdownButton.svelte";
  import Message from "../design/DesignMessage.svelte";
  import ForwardPage from "./ForwardPage.svelte";

  let { domain, t }: { domain: number; t: (key: string) => string } = $props();
  let accounts = $state<Account[]>([]), selected = $state(""), loaded = $state(false), error = $state("");
  onMount(() => {
    let active = true;
    async function load() {
      const available: Account[] = [];
      let next: number | null = null;
      do {
        const page = await readAccounts(domain, next);
        if (!active) return;
        available.push(...page.items.filter(account => account.can_use_web_mail && account.active));
        next = page.next;
      } while (next !== null);
      accounts = available;
      selected = available.length ? String(available[0].id) : "";
      loaded = true;
    }
    load().catch(e => { if (active) error = e instanceof ApiError ? e.code : "network"; });
    return () => { active = false; };
  });
</script>
{#if selected}
  <Dropdown label={t("accounts")} options={accounts.map(a => ({value: String(a.id), name: a.address}))} {selected} change={value => selected = value}/>
  {#key selected}<ForwardPage {t} account={Number(selected)}/>{/key}
{:else if error}<Message error text={t(error)}/>
{:else if loaded}<p>{t("emptyCreatedMail")}</p>
{:else}<p role="status">{t("loading")}</p>{/if}
