<script lang="ts">
  import { onDestroy, tick } from "svelte";
  type Sender = { from_name?: string | null; from_address?: string | null };
  let { label, value = $bindable(""), apply, load }: {
    label: string; value: string; apply: (value: string) => void;
    load: (offset: number) => Promise<{items: Sender[]; next: number | null}>;
  } = $props();
  const id = $props.id();
  let directory = $state<Sender[]>([]);
  const seen = new Set<string>();
  let offset: number | null = 0;
  let loading = false, disposed = false;
  let open = $state(false), active = $state(-1);
  const matches = $derived(directory.filter(sender => [sender.from_name, sender.from_address]
    .some(text => text?.toLowerCase().includes(value.trim().toLowerCase()))).slice(0, 10));
  const visible = $derived(open && !!value.trim() && matches.length > 0);
  onDestroy(() => { disposed = true; });

  async function populate() {
    if (loading) return;
    loading = true;
    try {
      while (!disposed && open && offset !== null) {
        const page = await load(offset);
        if (disposed) return;
        for (const sender of page.items) {
          const key = (sender.from_address || sender.from_name)?.trim().toLowerCase();
          if (key && !seen.has(key)) {
            seen.add(key);
            directory.push(sender);
          }
        }
        offset = page.next;
      }
    } catch {
      // Keep available suggestions and allow the typed search to be submitted.
    } finally { loading = false; }
  }
  function choose(sender: Sender) {
    value = sender.from_address || sender.from_name || "";
    open = false;
    active = -1;
    apply(value);
  }
  async function keydown(event: KeyboardEvent) {
    if (event.isComposing) return;
    if (event.key === "Escape") { open = false; active = -1; return; }
    if (!visible) return;
    if (event.key === "Enter" && active >= 0) {
      event.preventDefault();
      choose(matches[active]);
    } else if (event.key === "ArrowDown" || event.key === "ArrowUp") {
      event.preventDefault();
      active = event.key === "ArrowDown" ? (active + 1) % matches.length
        : active <= 0 ? matches.length - 1 : active - 1;
      await tick();
      document.getElementById(id + "-" + active)?.scrollIntoView({block: "nearest"});
    }
  }
  function focus(node: HTMLInputElement) { node.focus(); }
</script>
<form class="sender-search" onsubmit={(event) => { event.preventDefault(); open = false; apply(value); }}>
  <input type="text" role="combobox" aria-autocomplete="list" aria-label={label} aria-expanded={visible}
    aria-controls={id} aria-activedescendant={visible && active >= 0 ? id + "-" + active : undefined}
    autocomplete="off" use:focus bind:value onkeydown={keydown} onblur={() => open = false}
    oninput={(event) => { active = -1; open = !!event.currentTarget.value.trim(); if (open) void populate(); else apply(""); }}/>
  <ul {id} role="listbox" aria-label={label} hidden={!visible}>
    {#each matches as sender, i}
      <li role="option" aria-selected={active === i} id={id + "-" + i}>
        <button type="button" tabindex="-1" onmousedown={event => event.preventDefault()} onclick={() => choose(sender)}>
          {sender.from_name || sender.from_address}
          {#if sender.from_name && sender.from_address}<small>{sender.from_address}</small>{/if}
        </button>
      </li>
    {/each}
  </ul>
</form>
<style>
  .sender-search { width: 24ch; min-width: 0; margin-inline-end: var(--space-xs); }
  @media (max-width: 600px) {
    .sender-search { flex: 1; width: auto; }
  }
  .sender-search input { box-sizing: border-box; width: 100%; height: var(--control-height); border: 0; border-bottom: 1px solid var(--color-divider); border-radius: 0; padding: var(--space-xs) 0; background: transparent; color: var(--color-text); font: inherit; }
  .sender-search input:focus { outline: none; border-bottom-color: var(--color-primary); }
  .sender-search { position: relative; }
  ul { position: absolute; z-index: 3; top: 100%; right: 0; box-sizing: border-box; width: 100%; scrollbar-gutter: stable; max-height: 32vh; overflow: auto; margin: 0; padding: var(--space-xs); list-style: none; background: var(--color-surface); border: 1px solid var(--color-divider); border-radius: var(--radius-sm); box-shadow: var(--shadow-mid); }
  button { display: grid; width: 100%; padding: var(--space-xs) var(--space-sm); text-align: start; overflow-wrap: anywhere; border: 0; background: transparent; color: inherit; font: inherit; cursor: pointer; }
  li[aria-selected="true"], li:hover { background: var(--color-selected); }
  small { color: var(--color-text-secondary); }
</style>
