<script lang="ts">
  import { readLabels, saveLabel, defaultColor, type MailLabel } from "./mail-labels";
  import { onDestroy } from "svelte";
  import Button from "../design/DesignButton.svelte";
  import Dialog from "../design/DesignDialog.svelte";
  import Field from "../design/DesignTextField.svelte";
  import Icon from "../design/DesignIcon.svelte";

  let { login, t, createOnly = false, selected = "", choose, disabled = false }: { login: string; t: (key: string) => string; createOnly?: boolean; selected?: string; choose?: (name: string) => void; disabled?: boolean } = $props();
  const palette = [defaultColor, "#6d9c91", "#80a168", "#d2a063", "#c4828c", "#a08abe"];
  const labels = $derived(readLabels(login));
  let color = $state(defaultColor);
  let name = $state("");
  let error = $state("");
  let dialog: Dialog;

  let editing = $state<string>();
  let pending: ReturnType<typeof setTimeout>;
  onDestroy(() => clearTimeout(pending));

  function openEditor(label?: MailLabel) {
    clearTimeout(pending);
    editing = label?.id;
    name = label?.name ?? "";
    color = label?.color ?? defaultColor;
    error = "";
    dialog.open();
  }
  function select(event: MouseEvent, label: MailLabel) {
    clearTimeout(pending);
    if (event.detail === 0) choose?.(label.id);
    else if (event.detail === 1) pending = setTimeout(() => choose?.(label.id), 350);
  }
  function save(event: SubmitEvent) {
    event.preventDefault();
    const next = name.trim();
    if (!next) return;
    try {
      if (!saveLabel(login, { name: next, color }, editing)) {
        error = "mailLabelExists";
        return;
      }
      dialog.close();
    } catch { error = "mailLabelSaveFailed"; }
  }
</script>

<section class:sidebar={!createOnly} aria-label={t("mailLabels")}>
  <header><strong>{t(createOnly ? "addMailLabel" : "mailLabels")}</strong>
    <Button variant="plain" size="small" icon="plus" label={t("addMailLabel")} onclick={() => openEditor()}/>
  </header>
  {#if !createOnly && labels.length}
    <ul>{#each labels as label (label.id)}<li><button type="button" class="label-item" aria-pressed={selected === label.id} {disabled} onclick={event => select(event, label)} ondblclick={() => openEditor(label)} onkeydown={event => { if (event.key === "F2") { event.preventDefault(); openEditor(label); } }}><span class="tag" style:color={label.color}><Icon name="tag"/></span><span>{label.name}</span></button></li>{/each}</ul>
  {/if}
</section>
<Dialog bind:this={dialog} compact label={t(editing === undefined ? "addMailLabel" : "editMailLabel")} doneLabel={t("closeMenu")} headingIcon="tag">
  <form onsubmit={save}>
    <Field label={t("mailLabelName")} bind:value={name}/>
    <fieldset>
      <legend>{t("mailLabelColor")}</legend>
      <div class="palette">
        {#each palette as shade, i}
          <label class="swatch" style:--shade={shade} title={t("labelShade" + i)}>
            <input type="radio" name="label-shade" value={shade} bind:group={color} aria-label={t("labelShade" + i)}/>
            <span class="dot">{#if color === shade}<Icon name="check"/>{/if}</span>
          </label>
        {/each}
        <label class="custom" title={t("customLabelColor")}>
          <input type="color" bind:value={color} aria-label={t("customLabelColor")}/>
          <span class="dot" class:chosen={!palette.includes(color)} style:--shade={color}>
            <Icon name={palette.includes(color) ? "eyedropper" : "check"}/>
          </span>
        </label>
      </div>
    </fieldset>
    {#if error}<p role="alert">{t(error)}</p>{/if}
    <footer><Button type="submit" disabled={!name.trim()}>{t(editing === undefined ? "addMailLabel" : "saveMailLabel")}</Button></footer>
  </form>
</Dialog>

<style>
  section { margin-block-start: var(--space-md); padding-inline: var(--space-sm); }
  section.sidebar { padding-inline: 0; }
  header, li, footer { display: flex; align-items: center; gap: var(--space-sm); }
  header { justify-content: space-between; color: var(--color-text-secondary); }
  ul { list-style: none; margin: 0; padding: 0; }
  .label-item { display: flex; align-items: center; gap: var(--space-sm); width: 100%; padding: var(--space-xs) var(--space-sm); text-align: start; overflow-wrap: anywhere; border: 0; border-radius: var(--radius-sm); background: transparent; color: inherit; font: inherit; cursor: pointer; }
  .label-item:hover, .label-item[aria-pressed="true"] { background: var(--color-selected); color: var(--color-on-selected); }
  .tag { display: inline-flex; }
  fieldset { min-width: 0; margin: 0; padding: 0; border: 0; }
  legend { padding: 0; color: var(--color-text-secondary); font-size: var(--text-caption-size); }
  .palette { display: flex; flex-wrap: wrap; align-items: center; gap: var(--space-xs); margin-top: var(--space-xs); }
  .swatch, .custom { position: relative; display: grid; place-items: center; width: var(--control-height); height: var(--control-height); cursor: pointer; }
  .palette input { position: absolute; inset: 0; width: 100%; height: 100%; margin: 0; opacity: 0; cursor: pointer; }
  .dot { display: grid; place-items: center; width: var(--size-icon-large); height: var(--size-icon-large); border-radius: 50%; background: var(--shade); color: var(--color-text); pointer-events: none; }
  .dot :global([data-icon="check"]) {
    box-sizing: border-box;
    width: var(--size-icon);
    height: var(--size-icon);
    padding: var(--size-border);
    border-radius: 50%;
    background: var(--color-surface-raised);
  }
  input:focus-visible + .dot { outline: var(--size-focus-ring) solid var(--color-focus); outline-offset: var(--size-focus-ring); }
  .custom .dot:not(.chosen) { background: var(--color-surface); color: var(--color-text-secondary);  }
  form { display: grid; gap: var(--space-md); }
  footer { justify-content: flex-end; }
</style>
