<script lang="ts">
  let { recipients, t }: { recipients?: { to: string[]; cc: string[] } | null; t: (key: string) => string } = $props();
</script>

{#if recipients?.to.length}<div class="recipient">{t("toMail")} · <bdi>{recipients.to.join(", ")}</bdi></div>{/if}
{#if recipients?.cc.length}<div class="recipient">{t("ccMail")} · <bdi>{recipients.cc.join(", ")}</bdi></div>{/if}

<style>
  .recipient { overflow-wrap: anywhere; font-size: var(--text-caption-size); color: var(--color-text-secondary); }
</style>
