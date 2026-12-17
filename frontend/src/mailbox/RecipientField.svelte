<script lang="ts">
  import { getContext } from "svelte";
  import Dropdown from "../design/DesignDropdownButton.svelte";
  import { recipientContacts, type Contact } from "../pages/contactBook";

  const book = getContext<{ rows: () => Contact[]; refresh: () => Promise<void> }>(recipientContacts);
  let loading = $state(false);
  let loadError = $state(false);
  async function changeMode(next: string) {
    mode = next;
    if (next === "email") return;
    loading = true;
    loadError = false;
    try { await book.refresh(); }
    catch { loadError = true; }
    finally { loading = false; }
  }
  const contacts = $derived(book.rows() ?? []);
  let mode = $state("email");
  const people = $derived(contacts.filter(person => person.kind !== "group"));
  const choices = $derived(mode === "group"
    ? contacts.filter(group => group.kind === "group" && group.groupId && people.some(person => person.groupId === group.groupId))
        .map(group => ({ value: group.groupId!, name: group.name + " (" + people.filter(person => person.groupId === group.groupId).length + ")" }))
    : people.map(person => ({ value: person.email, name: person.name ? person.name + " · " + person.email : person.email })));
  function selectRecipient(selection: string) {
    const additions = mode === "group" ? people.filter(person => person.groupId === selection).map(person => person.email) : [selection];
    const existing = [...chips];
    const pending = tail.trim();
    if (complete(pending)) existing.push(pending);
    for (const address of additions) {
      if (!existing.includes(address)) existing.push(address);
    }
    value = [...existing, ...(!complete(pending) && pending ? [pending] : [])].join(", ");
    confirmed = !pending || complete(pending) ? value : null;
  }

  let { t, label, value = $bindable(""), disabled = false }: {
    t: (key: string) => string; label: string; value?: string; disabled?: boolean;
  } = $props();

  let confirmed = $state<string | null>(null);
  let editing = $state(false);
  let input = $state<HTMLInputElement>();

  // Quoted local parts can contain commas and spaces.
  function split(text: string) {
    const parts: string[] = [];
    let start = 0, quoted = false, escaped = false;
    for (let i = 0; i < text.length; i++) {
      const ch = text[i];
      if (escaped) { escaped = false; continue; }
      if (quoted && ch === "\\") { escaped = true; continue; }
      if (ch === '"') quoted = !quoted;
      if (!quoted && /[,;\n]/.test(ch)) {
        const part = text.slice(start, i).trim();
        if (part) parts.push(part);
        start = i + 1;
      }
    }
    return { parts, tail: text.slice(start).trimStart(), quoted };
  }
  function complete(text: string) {
    return /^(?:"(?:\\.|[^"\\])*"|[^\s@,;"<>]+)@(?:\[[^\]\s]+\]|[^\s@,;"<>]+)$/.test(text.trim());
  }
  const parsed = $derived(split(value));
  const closed = $derived(complete(parsed.tail) && (!editing || confirmed === value));
  const chips = $derived(closed ? [...parsed.parts, parsed.tail.trim()] : parsed.parts);
  const tail = $derived(closed ? "" : parsed.tail);

  function update(text: string) {
    const next = split(text);
    const addresses = [...chips, ...next.parts];
    value = [...addresses, next.tail].filter(Boolean).join(", ");
    confirmed = next.tail ? null : value;
  }
  function remove(index: number) {
    const remaining = chips.filter((_, i) => i !== index);
    const pending = tail;
    value = [...remaining, pending].filter(Boolean).join(", ");
    confirmed = pending ? null : value;
    input?.focus();
  }
  function keys(event: KeyboardEvent) {
    if (event.isComposing || event.keyCode === 229) return;
    if (event.key === "Backspace" && !tail && chips.length) {
      event.preventDefault();
      remove(chips.length - 1);
    } else if (event.key === "Enter" || (event.key === " " && complete(tail))) {
      event.preventDefault();
      if (complete(tail)) confirmed = value;
    } else if (event.key === "Tab" && complete(tail)) confirmed = value;
  }
</script>

<div class="addresses">
  <Dropdown variant="quiet" size="small" menuAlign="start" label={label + " · " + t("recipientSource")} selected={mode}
    options={[{value:"email", name:t("contactEmail")}, {value:"contact", name:t("recipientContact")}, {value:"group", name:t("recipientGroup")}]}
    disabled={disabled || loading} change={changeMode}/>
  {#if mode !== "email"}
    <Dropdown variant="quiet" size="small" menuAlign="start" label={label + " · " + t("recipientChoose")} selected=""
      displayValue={loading ? t("loading") : loadError ? t("contactStorageError") : choices.length ? t("recipientChoose") : t("recipientEmpty")} options={choices}
      disabled={disabled || loading || loadError || !choices.length} change={selectRecipient}/>
  {/if}
  {#each chips as address, i}
    <button type="button" class="chip" {disabled} aria-label={address}
      onclick={() => remove(i)} onkeydown={event => {
        if (event.key === "Backspace" || event.key === "Delete") {
          event.preventDefault(); remove(i);
        }
      }}><bdi>{address}</bdi><span aria-hidden="true">×</span></button>
  {/each}
  {#if mode === "email" || tail}
  <input bind:this={input} aria-label={label} {disabled} value={tail} type="text"
    inputmode="email" autocapitalize="none" spellcheck="false"
    onfocus={() => { if (closed) confirmed = value; editing = true; }}
    onblur={() => { editing = false; }}
    oninput={event => update(event.currentTarget.value)} onkeydown={keys}/>
  {/if}
</div>

<style>
  .addresses { display: flex; flex-wrap: wrap; align-items: center; gap: var(--space-xs); min-width: 0; min-height: var(--control-height); }
  .chip { display: inline-flex; align-items: center; max-width: 100%; min-width: 0; gap: var(--space-xs); padding: var(--space-xs) var(--space-sm); border: var(--size-border) solid var(--color-divider); border-radius: var(--radius-full); background: var(--color-soft); color: var(--color-text); font: inherit; cursor: pointer; }
  .chip bdi { overflow-wrap: anywhere; }
  input { flex: 1 1 8ch; min-width: 4ch; width: 0; min-height: var(--control-height); padding: 0; border: 0; background: transparent; color: inherit; font: inherit; }
  input:focus-visible {
    outline: none;
    box-shadow: inset 0 calc(-1 * var(--size-border)) var(--color-text-secondary);
  }
  @media (forced-colors: active) {
    input:focus-visible { border-bottom: var(--size-border) solid CanvasText; }
  }
</style>
