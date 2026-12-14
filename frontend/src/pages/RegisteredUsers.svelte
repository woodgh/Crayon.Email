<script lang="ts">
  import Card from "../design/DesignCard.svelte";
  import { api } from "../services/api";

  let { t }: { t: (key: string) => string } = $props();
  const users = api<string[]>("system/users");
</script>

<Card icon="accounts" title={t("users")}>
  {#await users}
    <p role="status">{t("loading")}</p>
  {:then logins}
    {#if logins.length}
      <table>
        <thead><tr><th scope="col">{t("username")}</th></tr></thead>
        <tbody>
          {#each logins as login (login)}
            <tr><td>{login}</td></tr>
          {/each}
        </tbody>
      </table>
    {:else}
      <p>{t("usersEmpty")}</p>
    {/if}
  {:catch}
    <p role="alert">{t("usersLoadError")}</p>
  {/await}
</Card>
