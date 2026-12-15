<script lang="ts">
  import { notify } from "./messages";
  let { text, error = false }: { text: string; error?: boolean } = $props();
  $effect(() => { notify(text, error); });
</script>
