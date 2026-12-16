<script lang="ts">
  import Button from "../design/DesignButton.svelte";
  import Dialog from "../design/DesignDialog.svelte";
  import Icon from "../design/DesignIcon.svelte";
  import MailLabels from "./MailLabels.svelte";
  import { assignedLabels, readLabels, setLabel } from "./mail-labels";

  let { login, mailbox, uid, t, editable = false, listAction = false }: {
    login: string; mailbox: number; uid: number; t: (key: string) => string; editable?: boolean; listAction?: boolean;
  } = $props();
  let dialog = $state<Dialog>();
  let error = $state(false);
  const assigned = $derived(assignedLabels(login, mailbox, uid));
  function toggle(name: string, input: HTMLInputElement) {
    try { setLabel(login, mailbox, uid, name, input.checked); error = false; }
    catch { input.checked = !input.checked; error = true; }
  }
</script>

{#snippet badges()}
  <span class="badges">
    {#each assigned as label (label.name)}
      <span class="badge"><span class="tag" style:color={label.color}><Icon name="tag"/></span>{label.name}</span>
    {/each}
  </span>
{/snippet}

{#if editable}
  {#if listAction && !assigned.length}
    <Button variant="plain" size="small" icon="tag" label={t("assignMailLabels")} onclick={() => { error = false; dialog?.open(); }}/>
  {:else if !listAction && assigned.length}
  <span class="label-action">
    <Button variant="plain" size="small"
      label={[t("assignMailLabels"), ...assigned.map(item => item.name)].join(" · ")}
      onclick={() => { error = false; dialog?.open(); }}>
      {@render badges()}
    </Button>
  </span>
  {/if}
  <Dialog bind:this={dialog} compact label={t("assignMailLabels")} doneLabel={t("closeMenu")} headingIcon="tag">
    {#each readLabels(login) as label (label.name)}
      <label class="choice">
        <input type="checkbox" checked={assigned.some(item => item.name === label.name)} onchange={e => toggle(label.name, e.currentTarget)}/>
        <span class="tag" style:color={label.color}><Icon name="tag"/></span>{label.name}
      </label>
    {/each}
    <MailLabels {login} {t} createOnly/>
    {#if error}<p role="alert">{t("mailLabelSaveFailed")}</p>{/if}
  </Dialog>
{:else if assigned.length}
  {@render badges()}
{/if}

<style>
  .label-action { min-width: 0; max-width: 100%; }
  .label-action :global(button) { height: auto; min-height: var(--control-height); }
  .label-action :global(.label) { white-space: normal; }

  .choice, .badges, .badge, .tag { display: inline-flex; align-items: center; gap: var(--space-xs); }
  .choice { min-height: var(--control-height); cursor: pointer; overflow-wrap: anywhere; }
  .badges { display: flex; flex-wrap: wrap; }
  .badge { max-width: 100%; font-size: var(--text-caption-size); overflow-wrap: anywhere; }
</style>
