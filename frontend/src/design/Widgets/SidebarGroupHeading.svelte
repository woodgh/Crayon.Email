<script lang="ts">
  import Button from "../DesignButton.svelte";
  let { title, addLabel, add, disabled = false }: {
    title: string; addLabel: string; add: () => void; disabled?: boolean;
  } = $props();
</script>

<header>
  <strong>{title}</strong>
  <Button variant="plain" size="small" icon="plus" label={addLabel} {disabled} onclick={add}/>
</header>

<style>
  header { display: flex; align-items: center; justify-content: space-between; gap: var(--space-sm); color: var(--color-text-secondary); }
</style>
