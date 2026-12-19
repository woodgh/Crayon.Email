<script lang="ts">
  import DesignMessage from "../design/DesignMessage.svelte";
  import { parseContacts } from "./contactImport";
  import TextArea from "../design/DesignTextArea.svelte";
  import Field from "../design/DesignTextField.svelte";
  import Button from "../design/DesignButton.svelte";

  import Dropdown from "../design/DesignDropdownButton.svelte";
  import Dialog from "../design/DesignDialog.svelte";

  import Icon from "../design/DesignIcon.svelte";
  import { contactBook, contactIcons, type ContactIcon, type Contact } from "./contactBook";

  let { t, scope, activeGroup, contacts, loadFailed, saved }: {
    t: (key: string) => string; scope: string; activeGroup: string; contacts: Contact[];
    loadFailed: boolean; saved: (scope: string, contacts: Contact[]) => void;
  } = $props();
  let saving = $state(false);
  let failed = $state(false);
  let input = $state("");
  const query = $derived(input.trim().toLowerCase());
  let dialog: Dialog, importDialog: Dialog;
  let importText = $state(""), importError = $state("");
  let fileRead = 0;
  let readingFile = $state(false);
  async function readFile(file?: File) {
    const version = ++fileRead;
    if (!file) { readingFile = false; return; }
    readingFile = true;
    importError = "";
    try {
      const content = await file.text();
      if (version === fileRead) importText = content;
    } catch {
      if (version === fileRead) importError = "contactImportInvalid";
    } finally {
      if (version === fileRead) readingFile = false;
    }
  }
  async function importRows() {
    if (saving || readingFile) return;
    const target = scope;
    saving = true;
    importError = "";
    try {
      const entries = parseContacts(importText, activeGroup);
      saved(target, await contactBook(target, entries));
      input = "";
      importDialog.close();
    } catch (error) {
      importError = error instanceof Error && error.message === "contactImportInvalid" ? error.message : "contactStorageError";
    } finally { saving = false; }
  }
  let email = $state(""), name = $state(""), description = $state("");
  let mode = $state<"group" | "email">("email");
  let icon = $state<ContactIcon>("contacts");
  const iconLabels = { contacts: "contacts", accounts: "contactGroup", mailbox: "mailbox", tag: "mailLabels", domains: "domains", security: "securityMenu", compose: "compose", settings: "settingsMenu",
    home: "iconHome", briefcase: "iconBriefcase", star: "iconStar", heart: "iconHeart", calendar: "iconCalendar", book: "iconBook", music: "iconMusic", camera: "iconCamera" } as const;
  let editingId = $state<number>();
  let groupId = $state("");
  const groups = $derived(contacts.filter(contact => contact.kind === "group"));
  const groupOptions = $derived([{value: "", name: t("noContactGroup")}, ...groups.map(group => ({ value: group.groupId!, name: group.name }))]);
  async function changeGroup(contact: Contact, value: string) {
    if (saving || contact.id === undefined || value === (contact.groupId ?? "")) return;
    saving = true;
    const currentScope = scope;
    try {
      const updated = await contactBook(currentScope, { ...contact, groupId: value });
      saved(currentScope, updated);
      failed = false;
    } catch {
      failed = true;
    } finally {
      saving = false;
    }
  }
  export function openAdd(kind: "group" | "email" = "email") {
    editingId = undefined;
    mode = kind;
    icon = kind === "group" ? "accounts" : "contacts";
    groupId = activeGroup;
    email = name = description = "";
    dialog.open();
  }
  export function openEdit(contact: Contact) {
    editingId = contact.id;
    mode = contact.kind ?? "email";
    icon = contact.icon ?? (mode === "group" ? "accounts" : "contacts");
    email = contact.email;
    name = contact.name;
    description = contact.description;
    groupId = contact.groupId ?? "";
    dialog.open();
  }
  async function save(event: SubmitEvent) {
    event.preventDefault();
    if (saving) return;
    saving = true;
    try {
      const rows = await contactBook(scope, { id: editingId, icon, email: email.trim(), name: name.trim(), description: description.trim(), ...(mode === "group" ? { kind: "group", groupId: editingId !== undefined ? groupId : crypto.randomUUID() } : { groupId }) });
      saved(scope, rows);
      failed = false;
      input = "";
      dialog.close();
    } catch {
      failed = true;
    } finally {
      saving = false;
    }
  }
  const rows = $derived(contacts.filter(({ name, email, groupId, kind }) =>
    kind !== "group" && (!activeGroup || groupId === activeGroup) &&
    [name, email].some(value => value.toLowerCase().includes(query))));
</script>

<form role="search" onsubmit={event => event.preventDefault()}>
  <Field type="search" label={t("contactSearch")} placeholder={t("contactSearch")} hideLabel required={false} bind:value={input}/>
  <Button type="button" variant="secondary" size="small" icon="plus" onclick={() => openAdd()}>{t("actionAdd")}</Button>
  <Button variant="secondary" size="small" disabled={saving || loadFailed} onclick={() => { importText = importError = ""; importDialog.open(); }}>{t("contactImport")}</Button>
</form>
<Dialog compact bind:this={importDialog} label={t("contactImport")} doneLabel={t("closeMenu")} ondismiss={() => { fileRead++; readingFile = false; }}>
  <form class="editor" onsubmit={event => { event.preventDefault(); void importRows(); }}>
    <label>CSV <input type="file" accept=".csv,.txt,text/csv,text/plain" disabled={saving} onchange={event => void readFile(event.currentTarget.files?.[0])}/></label>
    <TextArea label={t("contactImportList")} rows={5} bind:value={importText} disabled={saving || readingFile}/>
    {#if importError}<DesignMessage error text={t(importError)}/>{/if}
    <div class="actions"><Button type="submit" disabled={saving || readingFile || !importText.trim()}>{t("contactImport")}</Button></div>
  </form>
</Dialog>
{#if failed || loadFailed}<DesignMessage error text={t("contactStorageError")}/>{/if}
<div class="frame">
  <table aria-label={t("contacts")}>
    <colgroup><col class="name-column"/><col class="group-column"/><col/></colgroup>
    <thead><tr><th scope="col">{t("contactName")}</th><th scope="col" class="group-cell">{t("contactGroup")}</th><th scope="col">{t("contactEmail")}</th></tr></thead>
    <tbody>
      {#each rows as contact (contact.id)}
        <tr><td class="name-cell"><button type="button" onclick={() => openEdit(contact)}><Icon name={contact.icon ?? "contacts"}/>{contact.name}</button></td><td class="group-cell"><div class="group-picker">
          <Dropdown variant="quiet" size="small" menuAlign="center" label={t("contactGroup") + " · " + contact.name}
            options={groupOptions} selected={contact.groupId ?? ""} disabled={saving || loadFailed}
            change={value => void changeGroup(contact, value)}/>
        </div></td><td>{contact.email}</td></tr>
      {:else}
        <tr><td colspan="3" class="empty"><span role="status">{t(query ? "contactNoResults" : "contactsEmpty")}</span></td></tr>
      {/each}
    </tbody>
  </table>
</div>

{#snippet iconPicker()}
  <Dropdown iconGrid variant="quiet" size="small" menuAlign="start" label={t("contactChooseIcon")} selected={icon}
    options={contactIcons.map(value => ({ value, icon: value, name: t(iconLabels[value]) }))}
    change={value => { const choice = contactIcons.find(item => item === value); if (choice) icon = choice; }}>
    {#snippet triggerContent()}<Icon name={icon}/>{/snippet}
  </Dropdown>
{/snippet}
<Dialog compact bind:this={dialog} label={t(editingId !== undefined ? (mode === "group" ? "renameContactGroup" : "editContact") : mode === "group" ? "addContactGroup" : "addContactEmail")} doneLabel={t("closeMenu")}>
  <form class="editor" onsubmit={save}>
    {#if mode === "email"}
      <Field type="email" label={t("contactEmail")} bind:value={email}/>
      {#if editingId !== undefined && groups.length}
        <Dropdown label={t("contactGroup")} selected={groupId} change={value => groupId = value}
          options={groupOptions}/>
      {/if}
    {/if}
    <Field label={t("contactName")} bind:value={name} prefix={mode === "group" ? iconPicker : undefined}/>
    <Field label={t("domainDescription")} required={false} bind:value={description}/>
    {#if failed || loadFailed}<DesignMessage error text={t("contactStorageError")}/>{/if}
    <div class="actions">
      <Button variant="secondary" onclick={() => dialog.close()}>{t("cancelEdit")}</Button>
      <Button type="submit" disabled={saving || !name.trim() || (mode === "email" && !email.trim())}>{t(editingId !== undefined ? "saveShort" : "actionAdd")}</Button>
    </div>
  </form>
</Dialog>

<style>
  .editor { grid-template-columns: 1fr; gap: var(--space-md); }
  .actions { display: flex; justify-content: flex-end; gap: var(--space-sm); }
  td.name-cell { padding: 0; }
  .name-cell button { display: flex; align-items: center; gap: var(--space-sm); width: 100%; padding: var(--space-sm) var(--space-md); border: 0; background: transparent; color: inherit; font: inherit; text-align: start; overflow-wrap: anywhere; cursor: pointer; }
  .name-cell button:hover { text-decoration: underline; }
  form { display: grid; grid-template-columns: minmax(0, 1fr) auto auto; align-items: center; gap: var(--space-sm); }
  .frame { margin-top: var(--space-md); border: var(--size-border) solid var(--color-divider); border-radius: var(--radius-lg); }
  table { width: 100%; table-layout: fixed; border-collapse: collapse; }
  .name-column { width: 30%; }
  .group-column { width: 28%; }
  .group-cell { text-align: center; }
  .group-picker { display: inline-block; max-width: 100%; }
  th { background: var(--color-surface); }
  th:first-child { border-start-start-radius: var(--radius-lg); }
  th:last-child { border-start-end-radius: var(--radius-lg); }
  th, td { text-align: start; padding: var(--space-sm) var(--space-md); overflow-wrap: anywhere; }
  tbody tr { border-top: var(--size-border) solid var(--color-divider); }
  .empty { text-align: center; padding-block: var(--space-xxl); color: var(--color-text-secondary); }
</style>
