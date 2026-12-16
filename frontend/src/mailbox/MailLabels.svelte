<script lang="ts">
  import { readLabels, addLabel, defaultColor } from "./mail-labels";
  import Button from "../design/DesignButton.svelte";
  import Dialog from "../design/DesignDialog.svelte";
  import Field from "../design/DesignTextField.svelte";
  import Icon from "../design/DesignIcon.svelte";

  let { login, t, createOnly = false }: { login: string; t: (key: string) => string; createOnly?: boolean } = $props();
  const palette = [defaultColor, "#6d9c91", "#80a168", "#d2a063", "#c4828c", "#a08abe"];
  const labels = $derived(readLabels(login));
  let color = $state(defaultColor);
  let name = $state("");
  let error = $state("");
  let dialog: Dialog;

  function add(event: SubmitEvent) {
    event.preventDefault();
    const next = name.trim();
    if (!next) return;
    try {
      if (!addLabel(login, { name: next, color })) {
        error = "mailLabelExists";
        return;
      }
      dialog.close();
    } catch { error = "mailLabelSaveFailed"; }
  }
</script>

<section aria-label={t("mailLabels")}>
  <header><strong>{t(createOnly ? "addMailLabel" : "mailLabels")}</strong>
    <Button variant="plain" size="small" icon="plus" label={t("addMailLabel")} onclick={() => { name = ""; color = defaultColor; error = ""; dialog.open(); }}/>
  </header>
  {#if !createOnly && labels.length}
    <ul>{#each labels as label (label.name)}<li><span class="tag" style:color={label.color}><Icon name="tag"/></span><span>{label.name}</span></li>{/each}</ul>
  {/if}
</section>
<Dialog bind:this={dialog} compact label={t("addMailLabel")} doneLabel={t("closeMenu")} headingIcon="tag">
  <form onsubmit={add}>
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
            <Icon name={palette.includes(color) ? "plus" : "check"}/>
          </span>
        </label>
      </div>
    </fieldset>
    {#if error}<p role="alert">{t(error)}</p>{/if}
    <footer><Button type="submit" disabled={!name.trim()}>{t("addMailLabel")}</Button></footer>
  </form>
</Dialog>

<style>
  section { margin-block-start: var(--space-md); padding-inline: var(--space-sm); }
  header, li, footer { display: flex; align-items: center; gap: var(--space-sm); }
  header { justify-content: space-between; color: var(--color-text-secondary); }
  ul { list-style: none; margin: 0; padding: 0; }
  li { padding-block: var(--space-xs); overflow-wrap: anywhere; }
  .tag { display: inline-flex; }
  fieldset { min-width: 0; margin: 0; padding: 0; border: 0; }
  legend { padding: 0; color: var(--color-text-secondary); font-size: var(--text-caption-size); }
  .palette { display: flex; flex-wrap: wrap; align-items: center; gap: var(--space-xs); margin-top: var(--space-xs); }
  .swatch, .custom { position: relative; display: grid; place-items: center; width: var(--control-height); height: var(--control-height); cursor: pointer; }
  .palette input { position: absolute; inset: 0; width: 100%; height: 100%; margin: 0; opacity: 0; cursor: pointer; }
  .dot { display: grid; place-items: center; width: var(--space-lg); height: var(--space-lg); border-radius: 50%; background: var(--shade); color: #17191c; pointer-events: none; }
  input:checked + .dot, .dot.chosen { outline: var(--size-border) solid var(--color-text); outline-offset: var(--space-xxs); }
  input:focus-visible + .dot { outline: var(--size-focus-ring) solid var(--color-focus); outline-offset: var(--space-xxs); }
  .custom .dot:not(.chosen) { background: var(--color-surface); color: var(--color-text-secondary); border: var(--size-border) dashed var(--color-border-strong); }
  form { display: grid; gap: var(--space-md); }
  footer { justify-content: flex-end; }
</style>
