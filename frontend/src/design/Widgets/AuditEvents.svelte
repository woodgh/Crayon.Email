<script module lang="ts">
  export type AuditEvent = { id: number; occurred: number; actor: string; action: string; subject: string };
</script>
<script lang="ts">
  let {events,lang,t}: { events: AuditEvent[]; lang: string; t: (key:string)=>string } = $props();
</script>
{#if events.length}
  <div class="AuditEvents">
    <table aria-label={t("auditLog")}>
      <thead>
        <tr>
          <th scope="col">{t("auditActor")}</th>
          <th scope="col">{t("auditAction")}</th>
          <th scope="col">{t("auditTarget")}</th>
          <th scope="col">{t("auditTime")}</th>
        </tr>
      </thead>
      <tbody>
        {#each events as event (event.id)}
          {@const date = new Date(event.occurred * 1000)}
          <tr>
            <td>{event.actor}</td>
            <td><strong>{t("audit_" + event.action)}</strong></td>
            <td>{event.subject}</td>
            <td>
              <time datetime={date.toISOString()}>
                <span>{date.toLocaleDateString(lang)}</span>
                <span>{date.toLocaleTimeString(lang)}</span>
              </time>
            </td>
          </tr>
        {/each}
      </tbody>
    </table>
  </div>
{/if}

<style>
  .AuditEvents { min-width: 0; overflow-x: auto; }
  table {
    width: 100%;
    border-collapse: collapse;
    color: var(--color-text-secondary);
    font-size: var(--text-body-size);
    line-height: var(--text-body-line);
  }
  th, td { text-align: start; padding-block: var(--space-md); }
  th { font-size: var(--text-caption-size); white-space: nowrap; }
  td { border-top: var(--size-border) solid var(--color-border); overflow-wrap: anywhere; }
  :is(th, td):not(:last-child) { padding-inline-end: var(--space-sm); }
  :is(th, td):last-child { text-align: end; }
  strong {
    color: var(--color-text);
    font-weight: var(--text-body-bold-weight);
  }
  time {
    display: grid;
    white-space: nowrap;
    text-align: end;
    font-family: var(--font-family-mono);
    font-size: var(--text-caption-size);
    line-height: var(--text-caption-line);
    color: var(--color-text-secondary);
    font-variant-numeric: tabular-nums;
  }
</style>
