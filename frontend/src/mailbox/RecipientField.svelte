<script lang="ts">
  import { getContext, tick } from "svelte";
  import { contactBook, contactScopeKey, type Contact } from "../pages/contactBook";
  const scope = getContext<() => string>(contactScopeKey);
  const listId = $props.id();
  let query = $state<string | null>(null);
  let contacts = $state<Contact[]>([]);
  let status = $state("");
  let active = $state(0);
  const searching = $derived(query !== null);
  $effect(() => {
    if (!searching) return;
    const current = scope();
    let cancelled = false;
    contacts = [];
    status = "loading";
    contactBook(current).then(rows => {
      if (!cancelled) { contacts = rows; status = ""; }
    }).catch(() => { if (!cancelled) status = "contactStorageError"; });
    return () => { cancelled = true; };
  });
  let groups = $state<{id: string; name: string; addresses: string[]}[]>([]);
  const choices = $derived.by(() => {
    if (query === null) return [];
    const term = query.slice(1).trim().toLowerCase();
    const members = new Map<string, string[]>();
    for (const person of contacts) {
      if (!person.kind && person.groupId && person.email) {
        const group = members.get(person.groupId) ?? [];
        group.push(person.email);
        members.set(person.groupId, group);
      }
    }
    return contacts.flatMap(person => {
      const group = person.kind === "group";
      const addresses = group ? members.get(person.groupId ?? "") ?? [] : [person.email];
      if (!addresses.length || ![person.name, person.email].some(s => s.toLowerCase().includes(term))) return [];
      return [{groupId: group ? person.groupId : undefined, name: person.name, detail: group ? t("contactGroup") + " · " + addresses.length : person.email, addresses}];
    });
  });
  function choose(index: number) {
    const choice = choices[index];
    if (!choice) return;
    if (choice.groupId) {
      const selected = {id: choice.groupId, name: choice.name, addresses: [...new Set(choice.addresses)]};
      groups = [...groups.filter(group => group.id !== selected.id), selected];
    }
    value = [...new Set([...chips, ...choice.addresses])].join(", ");
    confirmed = value;
    query = null;
    input.focus();
  }
  let { t, label, value = $bindable(""), disabled = false }: {
    t: (key: string) => string; label: string; value?: string; disabled?: boolean;
  } = $props();

  let confirmed = $state<string | null>(null);
  let editing = $state(false);
  let input: HTMLInputElement;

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
    if (text.startsWith("@")) {
      query = text;
      active = 0;
      value = chips.join(", ");
      confirmed = value;
      return;
    }
    query = null;
    const next = split(text);
    const addresses = [...chips, ...next.parts];
    value = [...addresses, next.tail].filter(Boolean).join(", ");
    confirmed = next.tail ? null : value;
  }
  function remove(index: number) {
    const remaining = chips.filter((_, i) => i !== index);
    groups = groups.map(group => ({...group, addresses: group.addresses.filter(address => remaining.includes(address))})).filter(group => group.addresses.length);
    const pending = tail;
    value = [...remaining, pending].filter(Boolean).join(", ");
    confirmed = pending ? null : value;
    input.focus();
  }
  function keys(event: KeyboardEvent) {
    if (event.isComposing || event.keyCode === 229) return;
    if (searching) {
      if (event.key === "ArrowDown" || event.key === "ArrowUp") {
        event.preventDefault();
        event.stopPropagation();
        if (!choices.length) return;
        const step = event.key === "ArrowDown" ? 1 : -1;
        active = (active + step + choices.length) % choices.length;
        tick().then(() => document.getElementById(listId + "-" + active)?.scrollIntoView({block:"nearest"}));
      } else if (event.key === "Enter") {
        event.preventDefault();
        choose(active);
      } else if (event.key === "Escape") {
        event.preventDefault();
        query = null;
      }
      return;
    }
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
  {#each groups as group (group.id)}
    {@const count = group.addresses.filter(address => chips.includes(address)).length}
    {#if count}
      <span class="group-badge">{t("contactGroup")} · <strong>{group.name}</strong> · {count}</span>
    {/if}
  {/each}
  {#each chips as address, i}
    <button type="button" class="chip" {disabled} aria-label={address}
      onclick={() => remove(i)} onkeydown={event => {
        if (event.key === "Backspace" || event.key === "Delete") {
          event.preventDefault(); remove(i);
        }
      }}><bdi>{address}</bdi><span aria-hidden="true">×</span></button>
  {/each}
  <input bind:this={input} aria-label={label} {disabled} value={query ?? tail} type="text" role="combobox" aria-autocomplete="list"
    aria-expanded={searching} aria-controls={listId} aria-activedescendant={searching && choices[active] ? listId + "-" + active : undefined}
    inputmode="email" autocapitalize="none" spellcheck="false"
    onfocus={() => { if (closed) confirmed = value; editing = true; }}
    onblur={() => { editing = false; query = null; }}
    oninput={event => update(event.currentTarget.value)} onkeydown={keys}/>
  {#if searching}
    <div class="suggestions">
      <div role="listbox" id={listId} aria-label={label}>
        {#each choices as choice, index}
          <button type="button" role="option" tabindex="-1" id={listId + "-" + index} aria-selected={index === active}
            onpointermove={() => active = index} onmousedown={event => event.preventDefault()} onclick={() => choose(index)}>
            <strong>{choice.name}</strong><span>{choice.detail}</span>
          </button>
        {/each}
      </div>
      {#if !choices.length}<span role="status">{t(status || "contactNoResults")}</span>{/if}
    </div>
  {/if}
</div>

<style>
  .suggestions { position: absolute; inset-inline: 0; top: 100%; z-index: 4; max-height: 30vh; overflow: auto; background: var(--color-surface-raised); border: var(--size-border) solid var(--color-divider); border-radius: var(--radius-md); padding: var(--space-xs); }
  .suggestions button { display: flex; width: 100%; flex-wrap: wrap; gap: var(--space-sm); padding: var(--space-sm); font: inherit; color: inherit; background: transparent; border: 0; text-align: start; cursor: pointer; }
  .suggestions span { color: var(--color-text-secondary); }
  .suggestions button[aria-selected="true"] {
    background: var(--color-selected);
    color: var(--color-on-selected);
    box-shadow: inset var(--size-focus-ring) 0 currentColor;
  }
  .suggestions button[aria-selected="true"] span { color: inherit; }
  .addresses { position: relative; display: flex; flex-wrap: wrap; align-items: center; gap: var(--space-xs); min-width: 0; min-height: var(--control-height); }
  .chip { display: inline-flex; align-items: center; max-width: 100%; min-width: 0; gap: var(--space-xs); padding: var(--space-xs) var(--space-sm); border: var(--size-border) solid var(--color-divider); border-radius: var(--radius-full); background: var(--color-soft); color: var(--color-text); font: inherit; cursor: pointer; }
  .group-badge { padding: var(--space-xs) var(--space-sm); border-radius: var(--radius-md); background: var(--color-selected); color: var(--color-on-selected); overflow-wrap: anywhere; }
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
