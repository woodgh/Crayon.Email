<script lang="ts">
  let { label, value = $bindable(""), disabled = false }: {
    label: string; value?: string; disabled?: boolean;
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
    input.focus();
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
  {#each chips as address, i}
    <button type="button" class="chip" {disabled} aria-label={address}
      onclick={() => remove(i)} onkeydown={event => {
        if (event.key === "Backspace" || event.key === "Delete") {
          event.preventDefault(); remove(i);
        }
      }}><bdi>{address}</bdi><span aria-hidden="true">×</span></button>
  {/each}
  <input bind:this={input} aria-label={label} {disabled} value={tail} type="text"
    inputmode="email" autocapitalize="none" spellcheck="false"
    onfocus={() => { if (closed) confirmed = value; editing = true; }}
    onblur={() => { editing = false; }}
    oninput={event => update(event.currentTarget.value)} onkeydown={keys}/>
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
