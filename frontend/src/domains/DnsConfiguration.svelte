<script module lang="ts">
  import type { Plan, Policy, PublishedMx, RecordRow, CheckedRecord } from "./setupGuide";
  type ReverseCheck = {
    hostname: string;
    address: string;
    ptr: string;
    forward_confirmation: string | null;
  };

</script>

<script lang="ts">
  import DesignMessage from "../design/DesignMessage.svelte";
  import Icon from "../design/DesignIcon.svelte";
  import Dialog from "../design/DesignDialog.svelte";
  import DnsResultTable from "../design/Widgets/DnsResultTable.svelte";
  import HeadingLabel from "../design/Widgets/HeadingLabel.svelte";
  import PageTitle from "../design/Widgets/PageTitle.svelte";
  import {spfConfirmations,isConfirmed,confirmSenders} from "./spfConfirmation";
  import { suggestedMailHost, sharedSpfRow, zoneExportIssues, wizardPolicyRows, overviewDnsRows, guides, recordResult, inboundGuidance, policyKinds, providerRecord, setupGuide, type Provider } from "./setupGuide";
  import { verificationHelp } from "./verification";
  import { copyText } from "../services/clipboard";
  import { onMount, untrack } from "svelte";
  import { api } from "../services/api";
  import Button from "../design/DesignButton.svelte";
  import DnsProviderGuide from "./DnsProviderGuide.svelte";
  import Dropdown from "../design/DesignDropdownButton.svelte";
  import Field from "../design/DesignTextField.svelte";
  let {
    initial,
    updated,
    serverAdmin,
    domainId,
    lang,
    t,
    act,
    busy,
  }: {
    initial: Plan;
    updated?: (plan: Plan)=>void;
    serverAdmin: boolean;
    domainId: number;
    lang: string;
    t: (key: string) => string;
    act: (fn: () => Promise<void>) => Promise<void>;
    busy: boolean;
  } = $props();
  let plan = $state(untrack(() => initial));
  let hostname = $state(untrack(() => suggestedMailHost(plan, serverAdmin)));
  let ipv4 = $state(untrack(() => plan.settings?.ipv4 ?? ""));
  let ipv6 = $state(untrack(() => plan.settings?.ipv6 ?? ""));
  let confirmedFor = $state(
    untrack(() => (plan.settings?.ipv6_confirmed ? plan.settings.ipv6 : null)),
  );
  const clientServices = ["imap", "submission"] as const;
  const families = ["ipv4", "ipv6"] as const;
  type Family = typeof families[number];
  let selectedFamily = $state<Family>(untrack(() => serverAdmin && ipv6 && !ipv4 ? "ipv6" : "ipv4"));
  const familyOptions = families.map(value => ({value, name: value === "ipv4" ? "IPv4" : "IPv6"}));
  type ObservedAddresses = { ipv4: string | null; ipv6: string | null };
  let unavailableFamily = $state<Family | null>(null);
  async function detectAddresses() {
    const family = selectedFamily;
    unavailableFamily = null;
    const observed = await api<ObservedAddresses>(`domains/${domainId}/dns/public-addresses`, "POST");
    const address = observed[family];
    if (!address) {
      unavailableFamily = family;
      return false;
    }
    if (family === "ipv4") ipv4 = address;
    else {
      if (ipv6 !== address) confirmedFor = null;
      ipv6 = address;
    }
    return true;
  }
  const providerKey = $derived(`crayon.dns.provider.${domainId}.${plan.domain}`);
  let provider = $state<Provider>(untrack(() => {
    try {
      const saved = localStorage.getItem(providerKey);
      if (saved && Object.hasOwn(guides, saved)) return saved as Provider;
    } catch { /* Browser storage may be unavailable. */ }
    return "Generic";
  }));
  function selectProvider(value: Provider) {
    provider = value;
    try { localStorage.setItem(providerKey, value); } catch { /* Keep the in-memory selection. */ }
  }
  function previousChecks(current: Plan): CheckedRecord[] {
    const snapshot = current.verification;
    if (!snapshot || snapshot.results.length !== current.records.length) return [];
    return current.records.map((record, i) => ({
      record, checked_at: snapshot.checked_at, ...snapshot.results[i],
    }));
  }
  let checked = $state<CheckedRecord[]>(untrack(() => previousChecks(plan)));
  let relayPassed = $state(false);
  async function testRelay() {
    relayPassed = false;
    await api("domains/" + domainId + "/relay-test", "POST");
    relayPassed = true;
  }
  let notice = $state("");
  let ownership = $derived(plan.ownership);
  let ownershipStatus = $state("");
  async function refreshOwnership() {
    const current = await api<Plan>(endpoint);
    plan.forwarding_ownership = current.forwarding_ownership;
    plan.ownership = current.ownership;
  }
  async function checkOwnership() {
    ownershipStatus = "unreachable";
    const check = await api<{status: string; verified_at: number | null}>(endpoint + "/ownership/verify", "POST");
    if (ownership) ownership.verified_at = check.verified_at;
    if (!ownership || plan.forwarding_ownership) await refreshOwnership();
    ownershipStatus = check.status;
    updated?.(plan);
  }
  let spf = $state<Policy | null>(null);
  const directOnly = $derived(isConfirmed($spfConfirmations,domainId,plan));
  let policy = $state<Policy | null>(null);
  let mx = $state<PublishedMx | null>(null);
  async function inspectMx() {
    mx = null;
    mx = await api<PublishedMx>(endpoint + "/mx", "POST");
  }
  let reverseChecks = $state<ReverseCheck[]>([]);
  let checkingReverse = $state(false);
  let addresses = $derived(
    plan.records
      .filter((record) => record.kind === "A" || record.kind === "AAAA")
      .map((record) => record.value),
  );
  let statusDialog = $state<Dialog>();
  let selectedIssue = $state<{record: string; statusKey: string; help?: string; suggested?: RecordRow; published?: string; isOwnership: boolean} | null>(null);
  let verifying = $state(false);
  const endpoint = $derived("domains/" + domainId + "/dns");
  function resultFor(record: RecordRow) {
    return recordResult(checked, record);
  }
  const formId = $props.id();
  async function generateRecords() {
    let saved = false;
    try {
      saved = await save();
    } finally {
      if (!saved) await refreshPolicies();
    }
    if (saved) {
      await api(endpoint + "/signing-records","POST");
      plan = await api<Plan>(endpoint);
      updated?.(plan);
      await verify();
    }
  }
  async function save() {
    notice = "";
    const enteredAddress = selectedFamily === "ipv4" ? ipv4 : ipv6;
    if (serverAdmin && !enteredAddress.trim() && !(await detectAddresses())) return false;
    unavailableFamily = null;
    plan = await api<Plan>(endpoint, "PUT", {
      hostname: hostname.trim(),
      ipv4: ipv4.trim() || null,
      ...(serverAdmin && {
        ipv6: ipv6.trim() || null,
        ipv6_confirmed: !!ipv6.trim() && confirmedFor === ipv6.trim(),
      }),
    });
    hostname = plan.settings!.hostname;
    ipv4 = plan.settings!.ipv4 ?? "";
    ipv6 = plan.settings!.ipv6 ?? "";
    confirmedFor = plan.settings!.ipv6_confirmed ? ipv6 : null;
    checked = previousChecks(plan);
    reverseChecks = [];
    if (spf?.state !== "published" && spf?.state !== "duplicate" && spf?.state !== "review") spf = null;
    if(!isConfirmed($spfConfirmations,domainId,plan))confirmSenders(domainId,plan,false);
    updated?.(plan);
    return true;
  }
  async function verify() {
    verifying = true;
    notice = "";
    try {
      const results = await Promise.allSettled([
        api<CheckedRecord[]>(endpoint + "/verify", "POST").then(results => { checked = results; }),
        ...policyKinds.map(inspectPolicy),
        checkOwnership(),
        inspectMx(),
      ]);
      for (const result of results) {
        if (result.status === "rejected") throw result.reason;
      }
    } finally {
      verifying = false;
    }
  }
  const policyRequests = {spf: 0, dmarc: 0};
  let checkingPolicies = $state({spf: false, dmarc: false});
  async function inspectPolicy(kind: "spf" | "dmarc") {
    const request = ++policyRequests[kind];
    checkingPolicies[kind] = true;
    try {
      const body = kind === "spf" ? {direct_senders: serverAdmin && !plan.service_dns && directOnly ? addresses : []} : undefined;
      const result = await api<Policy>(endpoint + "/" + kind, "POST", body);
      if (request !== policyRequests[kind]) return;
      if (kind === "spf") spf = result;
      else policy = result;
    } catch (error) {
      if (request === policyRequests[kind]) {
        if (kind === "spf") spf = null;
        else policy = null;
      }
      throw error;
    } finally {
      if (request === policyRequests[kind]) checkingPolicies[kind] = false;
    }
  }
  async function refreshPolicies() {
    await Promise.allSettled(policyKinds.map(inspectPolicy));
  }
  onMount(() => {
    void refreshPolicies();
    if (!ownership) void act(async () => {
      plan.ownership = await api(endpoint + "/ownership", "POST");
    });
  });
  const sharedSpf = $derived(serverAdmin ? sharedSpfRow(plan, spf?.shared) : null);
  const rows = $derived(overviewDnsRows(plan, {spf, dmarc: policy}).flatMap(row =>
    row.policy === "spf" && sharedSpf ? [row, sharedSpf] : [row]));
  let exportAttempted = $state(false);
  const policyRows = $derived(wizardPolicyRows(plan, {spf, dmarc: policy}));
  const exportIssues = $derived(zoneExportIssues(plan, policyRows));
  async function exportCheckedZone() {
    await Promise.all(policyKinds.map(inspectPolicy));
    exportAttempted = true;
    if (exportIssues.length) return;
    const expected = Object.fromEntries(policyRows.map(row => [row.relative_name === "@" ? "spf" : "dmarc", row.value]));
    if (sharedSpf?.value) expected.shared_spf = sharedSpf.value;
    const zone = await api<string>(endpoint + "/zone", "POST", expected);
    const link = document.createElement("a");
    link.href = "data:text/dns;charset=utf-8," + encodeURIComponent(zone);
    link.download = plan.domain + ".zone";
    link.click();
  }
  async function verifyReverse() {
    checkingReverse = true;
    reverseChecks = [];
    notice = "";
    try {
      reverseChecks = await api<ReverseCheck[]>(endpoint + "/reverse", "POST");
    } finally {
      checkingReverse = false;
    }
  }
  async function copy(value: string) {
    notice = await copyText(value);
  }
</script>

<div class="dns-layout">
  <PageTitle icon="dns" title={t("dnsTitle")}/>
  <section class="server-panel">
  <header class="settings-heading"><h2><HeadingLabel icon="dns" text={t("overviewMailServer")}/></h2><span>{plan.domain}</span></header>
  {#if !plan.active}<p>{t("domainAccountsDisabled")}</p>{/if}
  <form id={formId}
    onsubmit={(e) => {
      e.preventDefault();
      void act(generateRecords);
    }}
  >
    <Field label={t("dnsHost")} bind:value={hostname} disabled={busy} />
    {#if serverAdmin}
    <Field label={t(selectedFamily === "ipv4" ? "dnsV4" : "dnsV6")}
      bind:value={() => selectedFamily === "ipv4" ? ipv4 : ipv6, value => {
        if (selectedFamily === "ipv4") ipv4 = value;
        else ipv6 = value;
      }} required={false} disabled={busy}>
      {#snippet prefix()}
        <Dropdown options={familyOptions} selected={selectedFamily} label={t("dnsIpFamily")}
          disabled={busy} variant="quiet" size="small" menuAlign="start"
          change={value => selectedFamily = value === "ipv6" ? "ipv6" : "ipv4"}/>
      {/snippet}
    </Field>
    {:else}
      <Field label={t("dnsV4")} bind:value={ipv4} placeholder="IPv4 · 203.0.113.10" required={false} disabled={busy}/>
    {/if}
    {#if unavailableFamily === selectedFamily}
      <DesignMessage text={t("dnsFamilyUnavailable").replace("{family}", selectedFamily === "ipv4" ? "IPv4" : "IPv6")}/>
    {/if}
    {#if selectedFamily === "ipv6" && ipv6.trim()}<label
        ><input
          type="checkbox"
          checked={confirmedFor === ipv6.trim()}
          onchange={(e) =>
            (confirmedFor = e.currentTarget.checked ? ipv6.trim() : null)}
          disabled={busy}
        />
        {t("dnsConfirmV6")}</label
      >{/if}
    {#if serverAdmin && plan.delivery_mode !== "relay" && !plan.service_dns && addresses.length}
      <label>
        <input type="checkbox" checked={directOnly} disabled={busy}
          onchange={event => { confirmSenders(domainId, plan, event.currentTarget.checked); spf = null; }}/>
        {t("spfDirect")}
      </label>
    {/if}
  </form>
  </section>
    <section class="records-panel">
    <header class="settings-heading"><h2><HeadingLabel icon="list" text={t("dnsRecordsHeading")}/></h2>
    <div class="record-actions">
      <Button icon="refresh" label={t("refreshDnsRecords")} variant="plain" size="small" disabled={busy} onclick={() => act(verify)}/>
      <Button icon="download" label={t("dnsExport")} variant="plain" size="small" disabled={busy} onclick={() => act(exportCheckedZone)}/>
      <Button type="submit" form={formId} disabled={busy}>{t("dnsGenerateRecords")}</Button>
    </div>
    </header>
    {#if exportAttempted && exportIssues.length}
      <DesignMessage error text={exportIssues.map(issue => t(issue === "dnsExportNeedsAddress" && !serverAdmin ? "dnsTenantMxHelp" : issue)).join("\n")}/>
    {/if}
    <DnsProviderGuide {t} bind:selected={() => provider, selectProvider} />
    <DnsResultTable label={t("dnsRecordsHeading")}
      headers={[t("wizardStatus"), t("wizardType"), t("dnsFullName"), t("dnsRelative"), t("dnsValue"), t("dnsTtlSeconds"), t("dnsPriority")]}>
      {#snippet body()}
        {#each rows as raw}
          {@const record = providerRecord(raw, provider)}
          {@const result = resultFor(raw)}
          {@const policyRow = "policy" in raw ? raw : undefined}
          {@const isOwnership = raw === ownership?.record}
          {@const checking = verifying || (policyRow?.policy === "spf" && checkingPolicies.spf) || (policyRow?.policy === "dmarc" && checkingPolicies.dmarc)}
          {@const state = checking ? "verifying" : isOwnership ? (ownershipStatus || (ownership?.verified_at != null ? "verified" : "pending")) : policyRow?.status ?? result?.status ?? "pending"}
          {@const statusKey = (!checking && policyRow?.statusKey) || ("dns_" + state)}
          {@const sourcePolicy = record.relative_name === "_spf" ? spf?.shared : spf}
          {@const suggested = !checking && policyRow?.policy === "spf" && raw.value && raw.value === sourcePolicy?.suggestion ? record : undefined}
          {@const subtype = isOwnership ? t("dnsOwnership") : policyRow?.policy?.toUpperCase()}
          {@const recordLabel = [record.kind, subtype, record.fqdn].filter(Boolean).join(" · ")}
          {@const help = isOwnership ? "dnsOwnershipHelp" : policyRow ? undefined : verificationHelp(record.kind, state, result?.conflict)}
          {@const success = state === "verified" || state === "published"}
          {@const tenantSpf = !serverAdmin && policyRow?.policy === "spf" && !success}
          <tr>
            <td>
              <button class="record-status" class:success class:guide={tenantSpf} type="button" aria-haspopup="dialog"
                aria-label={recordLabel + " · " + t(statusKey)} title={t(statusKey)}
                onclick={() => {
                  selectedIssue = {record: recordLabel, statusKey, help, suggested, published: suggested ? sourcePolicy?.values[0] : undefined, isOwnership};
                  statusDialog?.open();
                }}>
                {#if success}✓{:else if tenantSpf}<Icon name={suggested || checking || state === "pending" || state === "missing" ? "clock" : "search"}/>{:else}!{/if}
              </button>
            </td>
            <td>{record.kind}{subtype ? " · " + subtype : ""}</td>
            {#each [record.fqdn, record.relative_name, record.value] as value, column}
              <td>{#if column === 2 && suggested}<small>{t("dnsSuggestedValue")}</small>{/if}{#if value}<Button size="small" variant="plain" icon="copy" onclick={() => copy(value)}>{value}</Button>
                {:else if value === record.value}—{:else}{t(value === null ? "dnsExternal" : "dnsLeaveEmpty")}{/if}</td>
            {/each}
            <td>{plan.ttl_seconds}</td><td>{record.priority ?? "—"}</td>
          </tr>
        {/each}
      {/snippet}
    </DnsResultTable>
    <Dialog bind:this={statusDialog} compact label={t("wizardStatus")} doneLabel={t("closeMenu")}>
      {#if selectedIssue}
        <strong>{selectedIssue.record}</strong>
        {#if selectedIssue.suggested}
          {@const entry = selectedIssue.suggested}
          <p>{t("dnsPublishSpfHelp")}</p>
          <dl>
            <dt>{t("dnsRelative")}</dt><dd><code>{entry.relative_name || t("dnsLeaveEmpty")}</code></dd>
            {#if selectedIssue.published}<dt>{t("dnsObservedTxt")}</dt><dd><code>{selectedIssue.published}</code></dd>{/if}
            <dt>{t("dnsSuggestedValue")}</dt><dd><Button size="small" variant="plain" icon="copy" onclick={() => copy(entry.value)}>{entry.value}</Button></dd>
          </dl>
        {:else}
          <p>{t(selectedIssue.statusKey)}</p>
        {/if}
        {#if selectedIssue.help}<p>{t(selectedIssue.help)}</p>{/if}
        {#if selectedIssue.isOwnership}
          {#if ownership?.verified_at}<p>{t("dnsLastOwnership")} · {new Date(ownership.verified_at * 1000).toLocaleString(lang)}</p>{/if}
          {#if plan.forwarding_ownership}
            {@const gate = plan.forwarding_ownership}
            <p>{t(gate.permitted ? "ownershipForwardAllowed" : "ownershipForwardBlocked")} ·
              <time datetime={new Date(gate.checked_at * 1000).toISOString()}>{new Date(gate.checked_at * 1000).toLocaleString(lang)}</time>
            </p>
            {#if gate.recheck.state === "scheduled"}
              <p>{t("ownershipRecheckAt")} <time datetime={new Date(gate.recheck.at * 1000).toISOString()}>{new Date(gate.recheck.at * 1000).toLocaleString(lang)}</time></p>
            {:else}
              <p>{t("ownershipRecheck_" + gate.recheck.state)}</p>
            {/if}
          {/if}
        {/if}
      {/if}
    </Dialog>
    <section class="connection-guide" aria-label={t("clientSettings")}>
      <h2><HeadingLabel icon="connections" text={t("clientSettings")}/></h2>
      <div class="host-row"><span>{t("dnsHost")}</span><strong>{plan.settings?.hostname || t("clientHostMissing")}</strong></div>
      <div class="client-services">
        {#each clientServices as service}
          <section class="client-service" aria-label={t(service)}>
            <h3><HeadingLabel icon={service === "imap" ? "mailbox" : "send"} text={t(service)}/></h3>
            {#each plan.client_listeners[service] as listener}
              <div class="endpoint">
                <strong>{t("mailPort").replace("{port}", String(listener.port))}</strong>
                <span>{listener.implicit_tls ? "SSL/TLS" : "STARTTLS"}</span>
                {#if listener.loopback}<small>{t("clientLoopback")}</small>{/if}
              </div>
            {:else}
              <p>{t("clientDisabled")}</p>
            {/each}
          </section>
        {/each}
      </div>
      {#if clientServices.some(service => plan.client_listeners[service].length)}
        <p>{t("clientNetworkHelp")}</p>
      {/if}
    </section>
    <div class="actions export-actions">
      {#if guides[provider]}
        <a href={guides[provider]} target="_blank" rel="noopener noreferrer">{t("dnsProviderDocs")}</a>
      {/if}
      <a href={"data:text/plain;charset=utf-8," + encodeURIComponent(setupGuide(plan, provider, { spf, dmarc: policy }, t, mx, { results: checked, locale: lang }))}
        download={plan.domain + "-dns.txt"}>{t("dnsDownloadGuide")}</a>
    </div>
    </section>
  {#if plan.settings}
    {#if addresses.length}
      <section class="record" aria-label={t("dnsReverse")}>
        <h2><HeadingLabel icon="search" text={t("dnsReverse")}/></h2>
        <div>{t("dnsReverseHelp")}</div>
        <div>{t("dnsHost")} <code>{plan.settings.hostname}</code></div>
        {#each addresses as address}
          {@const result = reverseChecks.find(
            (check) =>
              check.address === address &&
              check.hostname === plan.settings?.hostname,
          )}
          {@const ptrHelp = verificationHelp("PTR", result?.ptr)}
          {@const forwardHelp = verificationHelp("forward", result?.forward_confirmation)}
          <div class="record">
            <strong>{address}</strong>
            <DnsResultTable label={address} headers={[t("dnsPtrMatch"), t("dnsForwardMatch")]}
              rows={[[t("dns_" + (checkingReverse ? "verifying" : result?.ptr ?? "pending")),
                t("dns_" + (checkingReverse ? "verifying" : result?.forward_confirmation ?? (result ? "skipped" : "pending")))]]}/>
            {#if ptrHelp}<p>{t(ptrHelp)}</p>{/if}
            {#if forwardHelp}<p>{t(forwardHelp)}</p>{/if}
          </div>
        {/each}
        <Button
          disabled={busy}
          variant="secondary"
          onclick={() => act(verifyReverse)}>{t("dnsCheckReverse")}</Button
        >
      </section>
    {/if}
  {/if}
  <section class="diagnostics" aria-label={t("dnsDiagnosticsHeading")}>
    <h2 class="diagnostics-heading"><HeadingLabel icon="monitor" text={t("dnsDiagnosticsHeading")}/></h2>
  <section class="record" aria-label={t("inboundListener")}>
    <h2><HeadingLabel icon="connections" text={t("inboundListener")}/></h2>
    {#each inboundGuidance(plan.inbound_smtp, t) as line}
      <p>{line}</p>
    {/each}

  </section>

  {#if serverAdmin && plan.delivery_mode === "relay"}
    <div class="actions"><Button variant="secondary" disabled={busy} onclick={() => act(testRelay)}>{t("testRelay")}</Button></div>
    {#if relayPassed}<DesignMessage text={t("relayTestPassed")}/>{/if}
  {/if}
  {#if plan.settings}
    <section class="record" aria-label={t("mailTlsTitle")}>
      <h2><HeadingLabel icon="security" text={t("mailTlsTitle")}/></h2>
      {#if plan.mail_tls?.state === "active"}
        <p>{plan.settings.hostname} · {t(plan.mail_tls.hostname_matches ? "mailTlsMatch" : "mailTlsMismatch")}</p>
        <p>{t("tlsValidity_" + plan.mail_tls.validity.status)} · {new Date(plan.mail_tls.validity.expires_at * 1000).toLocaleString(lang)}</p>
      {:else}
        <p>{t(plan.mail_tls?.state === "inactive" ? "mailTlsInactive" : "overviewUnknown")}</p>
      {/if}
    </section>
  {/if}
  </section>
  {#if notice}<DesignMessage text={t(notice)}/>{/if}
</div>

<style>
  .dns-layout, .server-panel, .records-panel { display: grid; min-width: 0; }
  .dns-layout { gap: var(--space-xl); }
  .server-panel, .records-panel { gap: var(--space-md); }
  .records-panel { border-top: var(--size-border) solid var(--color-divider); padding-top: var(--space-lg); }
  .record-actions { display: flex; gap: var(--space-xs); margin-inline-start: auto; }
  .settings-heading { justify-content: space-between; }
  .connection-guide { display: grid; gap: var(--space-md); padding-block: var(--space-lg); }
  .host-row, .endpoint { display: flex; align-items: baseline; flex-wrap: wrap; gap: var(--space-sm); }
  .host-row strong { overflow-wrap: anywhere; }
  .host-row span, .endpoint span, .endpoint small, .connection-guide p { color: var(--color-text-secondary); }
  .client-services { display: grid; grid-template-columns: repeat(2,minmax(0,1fr)); gap: var(--space-sm); }
  .client-service { display: grid; align-content: start; gap: var(--space-sm); padding: var(--space-lg); background: var(--color-neutral-soft); border-radius: var(--radius-md); }
  .client-service h3 { margin: 0; font-size: var(--text-body-size); }
  .connection-guide p { margin: 0; }
  .endpoint small { flex-basis: 100%; }
  @media (max-width: 600px) { .client-services { grid-template-columns: 1fr; } }
  .export-actions { justify-content: flex-end; }
  .settings-heading { display: flex; flex-wrap: wrap; align-items: baseline; gap: var(--space-sm); }
  .settings-heading span { color: var(--color-text-secondary); overflow-wrap: anywhere; }
  form { display: grid; gap: var(--space-md); }
  .diagnostics-heading { padding-block: var(--space-md); }
  .diagnostics { border-block-start: var(--size-border) solid var(--color-divider); }
  .record-status {
    display: inline-grid;
    place-items: center;
    min-width: var(--space-xl);
    min-height: var(--space-xl);
    padding: 0;
    border-radius: 50%;
    background: var(--color-warning-soft);
    color: var(--color-warning);
  }
  .record-status { border: 0; cursor: pointer; font: inherit; font-weight: bold; }
  .record-status.guide {
    background: var(--color-neutral-soft);
    color: var(--color-on-neutral-soft);
  }
  .record-status.success { color: var(--color-success); background: color-mix(in srgb, var(--color-success) 14%, transparent); }

  .record {
    min-width: 0;
    padding-block: var(--space-md);
    border-top: var(--size-border) solid var(--color-border);
    display: grid;
    gap: var(--space-sm);
  }
  h2 {
    margin: 0;
    font-size: var(--text-callout-size);
  }
</style>
