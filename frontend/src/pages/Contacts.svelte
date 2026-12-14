<script lang="ts">
  import Field from "../design/DesignTextField.svelte";
  import Button from "../design/DesignButton.svelte";

  import Dialog from "../design/DesignDialog.svelte";

  type Contact = { name: string; email: string; description: string };
  let { t, contacts, add }: {
    t: (key: string) => string;
    contacts: Contact[];
    add: (contact: Contact) => void;
  } = $props();
  let input = $state("");
  let query = $state("");
  let dialog: Dialog;
  let email = $state(""), name = $state(""), description = $state("");
  export function openAdd() {
    email = name = description = "";
    dialog.open();
  }
  function save(event: SubmitEvent) {
    event.preventDefault();
    add({ email: email.trim(), name: name.trim(), description: description.trim() });
    input = query = "";
    dialog.close();
  }
  const rows = $derived(contacts.filter(({ name, email }) =>
    [name, email].some(value => value.toLowerCase().includes(query))));
</script>

<form role="search" onsubmit={event => { event.preventDefault(); query = input.trim().toLowerCase(); }}>
  <Field type="search" label={t("contactSearch")} placeholder={t("contactSearch")} hideLabel required={false} bind:value={input}/>
  <Button type="submit" variant="secondary" size="small">{t("searchMail")}</Button>
</form>
<div class="frame">
  <table aria-label={t("contacts")}>
    <thead><tr><th scope="col">{t("contactName")}</th><th scope="col">{t("contactEmail")}</th></tr></thead>
    <tbody>
      {#each rows as contact}
        <tr><td>{contact.name}{#if contact.description}<small>{contact.description}</small>{/if}</td><td>{contact.email}</td></tr>
      {:else}
        <tr><td colspan="2" class="empty"><span role="status">{t(query ? "contactNoResults" : "contactsEmpty")}</span></td></tr>
      {/each}
    </tbody>
  </table>
</div>

<Dialog compact bind:this={dialog} label={t("addContact")} doneLabel={t("closeMenu")}>
  <form class="editor" onsubmit={save}>
    <Field type="email" label={t("contactEmail")} bind:value={email}/>
    <Field label={t("contactName")} bind:value={name}/>
    <Field label={t("domainDescription")} required={false} bind:value={description}/>
    <div class="actions">
      <Button variant="secondary" onclick={() => dialog.close()}>{t("cancelEdit")}</Button>
      <Button type="submit" disabled={!name.trim() || !email.trim()}>{t("actionAdd")}</Button>
    </div>
  </form>
</Dialog>

<style>
  .editor { grid-template-columns: 1fr; gap: var(--space-md); }
  .actions { display: flex; justify-content: flex-end; gap: var(--space-sm); }
  small { display: block; color: var(--color-text-secondary); }
  form { display: grid; grid-template-columns: minmax(0, 1fr) auto; align-items: center; gap: var(--space-sm); }
  form[role="search"] { --control-height: var(--input-small-height); }
  form[role="search"] :global(.DesignButton) { padding-block: 0; }
  .frame { margin-top: var(--space-md); border: var(--size-border) solid var(--color-divider); border-radius: var(--radius-lg); overflow: hidden; }
  table { width: 100%; table-layout: fixed; border-collapse: collapse; }
  thead { background: var(--color-surface); }
  th, td { text-align: start; padding: var(--space-sm) var(--space-md); overflow-wrap: anywhere; }
  tbody tr { border-top: var(--size-border) solid var(--color-divider); }
  .empty { text-align: center; padding-block: var(--space-xxl); color: var(--color-text-secondary); }
</style>
