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
  import Dialog from "../design/DesignDialog.svelte";
  import DnsResultTable from "../design/Widgets/DnsResultTable.svelte";
  import HeadingLabel from "../design/Widgets/HeadingLabel.svelte";
  import PageTitle from "../design/Widgets/PageTitle.svelte";
  import {spfConfirmations,isConfirmed,confirmSenders} from "./spfConfirmation";
  import { overviewDnsRows, serviceSpf, hasServiceInclude, guides, recordResult, inboundGuidance, publishedMxResult, policyKinds, policyRecord, providerRecord, setupGuide, type Provider } from "./setupGuide";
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
  let hostname = $state(untrack(() => plan.settings?.hostname ?? ""));
  let ipv4 = $state(untrack(() => plan.settings?.ipv4 ?? ""));
  let ipv6 = $state(untrack(() => plan.settings?.ipv6 ?? ""));
  let confirmedFor = $state(
    untrack(() => (plan.settings?.ipv6_confirmed ? plan.settings.ipv6 : null)),
  );
  const clientServices = ["imap", "submission"] as const;
  const families = ["ipv4", "ipv6"] as const;
  type Family = typeof families[number];
  let selectedFamily = $state<Family>(untrack(() => ipv6 && !ipv4 ? "ipv6" : "ipv4"));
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
  let provider = $state<Provider>("Generic");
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
    ownershipStatus = "";
  }
  async function checkOwnership() {
    const check = await api<{status: string; verified_at: number | null}>(endpoint + "/ownership/verify", "POST");
    if (ownership) ownership.verified_at = check.verified_at;
    if (plan.forwarding_ownership) await refreshOwnership();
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
  let selectedIssue = $state<{record: string; status: string; help: string} | null>(null);
  let verifying = $state(false);
  const endpoint = $derived("domains/" + domainId + "/dns");
  function resultFor(record: RecordRow) {
    return recordResult(checked, record);
  }
  async function save() {
    notice = "";
    const enteredAddress = selectedFamily === "ipv4" ? ipv4 : ipv6;
    if ((serverAdmin || !plan.service_dns) && !enteredAddress.trim() && !(await detectAddresses())) return;
    unavailableFamily = null;
    plan = await api<Plan>(endpoint, "PUT", {
      hostname: hostname.trim(),
      ipv4: ipv4.trim() || null,
      ipv6: ipv6.trim() || null,
      ipv6_confirmed: !!ipv6.trim() && confirmedFor === ipv6.trim(),
    });
    hostname = plan.settings!.hostname;
    ipv4 = plan.settings!.ipv4 ?? "";
    ipv6 = plan.settings!.ipv6 ?? "";
    confirmedFor = plan.settings!.ipv6_confirmed ? ipv6 : null;
    checked = previousChecks(plan);
    reverseChecks = [];
    if (spf?.state !== "published" && spf?.state !== "duplicate" && spf?.state !== "review") spf = null;
    if(!isConfirmed($spfConfirmations,domainId,plan))confirmSenders(domainId,plan,false);
    await refreshPolicies();
    updated?.(plan);
  }
  async function verify() {
    verifying = true;
    notice = "";
    try {
      await Promise.all([
        api<CheckedRecord[]>(endpoint + "/verify", "POST").then(results => { checked = results; }),
        refreshPolicies(),
      ]);
    } finally {
      verifying = false;
    }
  }
  async function inspectPolicy(kind: string) {
    if (kind === "spf") {
      spf = null;
      notice = "";
      spf = await api<Policy>(endpoint + "/spf", "POST", {
        direct_senders: !plan.service_dns && directOnly ? addresses : [],
      });
      return;
    }
    policy = null;
    notice = "";
    policy = await api<Policy>(endpoint + "/dmarc", "POST");
  }
  async function refreshPolicies() {
    await Promise.allSettled(policyKinds.map(inspectPolicy));
  }
  onMount(() => { void refreshPolicies(); });
  const rows = $derived(overviewDnsRows(plan, {spf, dmarc: policy}));
  const exportPolicies = $derived({
    spf: policyRecord(plan, "spf", spf)?.value ?? null,
    dmarc: policyRecord(plan, "dmarc", policy)?.value ?? null,
  });
  async function exportCheckedZone() {
    const zone = await api<string>(endpoint + "/zone", "POST", exportPolicies);
    const link = document.createElement("a");
    link.href = "data:text/dns;charset=utf-8," + encodeURIComponent(zone);
    link.download = "mail.zone";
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
  <form
    onsubmit={(e) => {
      e.preventDefault();
      void act(save);
    }}
  >
    <Field label={t("dnsHost")} bind:value={hostname} disabled={busy} />
    {#if serverAdmin || !plan.service_dns}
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
    {#if unavailableFamily === selectedFamily}
      <p role="status">{t("dnsFamilyUnavailable").replace("{family}", selectedFamily === "ipv4" ? "IPv4" : "IPv6")}</p>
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
    {/if}
    <div class="actions form-actions">
      <Button type="submit" disabled={busy}>{t("dnsGenerateRecords")}</Button>
    </div>
  </form>
  </section>
    <section class="records-panel">
    <header class="settings-heading"><h2><HeadingLabel icon="list" text={t("dnsRecordsHeading")}/></h2>
    {#if checked.length}
      <p>{t("dnsLastChecked")} · {new Date(checked[0].checked_at * 1000).toLocaleString(lang)}</p>
    {/if}
    <Button icon="refresh" label={t("refreshDnsRecords")} variant="plain" size="small" disabled={busy} onclick={() => act(verify)}/>
    </header>
    <DnsProviderGuide {t} {busy} bind:selected={provider} lookup={() => act(verify)} />
    <DnsResultTable label={t("dnsRecordsHeading")}
      headers={[t("wizardType"), t("dnsFullName"), t("dnsRelative"), t("dnsValue"), t("dnsTtlSeconds"), t("dnsPriority"), t("wizardStatus")]}>
      {#snippet body()}
        {#each rows as raw}
          {@const record = providerRecord(raw, provider)}
          {@const result = resultFor(raw)}
          {@const policyRow = "policy" in raw ? raw : undefined}
          {@const state = verifying ? "verifying" : policyRow?.status ?? result?.status ?? (raw === ownership?.record && ownership.verified_at != null ? "verified" : "pending")}
          {@const help = policyRow ? null : verificationHelp(record.kind, state, result?.conflict)}
          <tr>
            <td>{record.kind}{policyRow ? " · " + policyRow.policy?.toUpperCase() : ""}</td>
            {#each [record.fqdn, record.relative_name, record.value] as value}
              <td>{#if value}<Button size="small" variant="plain" icon="copy" onclick={() => copy(value)}>{value}</Button>
                {:else if value === record.value}—{:else}{t(value === null ? "dnsExternal" : "dnsLeaveEmpty")}{/if}</td>
            {/each}
            <td>{plan.ttl_seconds}</td><td>{record.priority ?? "—"}</td>
            <td>{#if help}
              <button class="missing-status" type="button" aria-haspopup="dialog"
                aria-label={t("dns_" + state) + " · " + record.kind + " " + record.fqdn}
                onclick={() => {
                  selectedIssue = {record: record.kind + " · " + record.fqdn, status: state, help};
                  statusDialog?.open();
                }}>!</button>
              {:else}{t(policyRow?.statusKey ?? ("dns_" + state))}{/if}</td>
          </tr>
        {/each}
      {/snippet}
    </DnsResultTable>
    <Dialog bind:this={statusDialog} compact label={selectedIssue ? t("dns_" + selectedIssue.status) : t("wizardStatus")} doneLabel={t("closeMenu")}>
      {#if selectedIssue}
        <strong>{selectedIssue.record}</strong>
        <p>{t(selectedIssue.help)}</p>
      {/if}
    </Dialog>
    <div class="actions export-actions">
      {#if guides[provider]}
        <a href={guides[provider]} target="_blank" rel="noopener noreferrer">{t("dnsProviderDocs")}</a>
      {/if}
      <a href={"data:text/plain;charset=utf-8," + encodeURIComponent(setupGuide(plan, provider, { spf, dmarc: policy }, t, mx, { results: checked, locale: lang }))}
        download={plan.domain + "-dns.txt"}>{t("dnsDownloadGuide")}</a>
      {#if exportPolicies.spf || exportPolicies.dmarc}
        <Button variant="secondary" disabled={busy} onclick={() => act(exportCheckedZone)}>{t("dnsExport")}</Button>
      {:else}
        <a href={"/api/" + endpoint + "/zone"} download="mail.zone">{t("dnsExport")}</a>
      {/if}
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
  <section class="stack" aria-label={t("dnsOwnership")}>
    <h2><HeadingLabel icon="admins" text={t("dnsOwnership")}/></h2>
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
      <Button variant="secondary" disabled={busy} onclick={()=>act(refreshOwnership)}>{t("refreshMail")}</Button>
    {/if}
    {#if ownership}
      <p>{t("dnsOwnershipHelp")}</p>
      <DnsResultTable label={t("dnsOwnership")} headers={[t("wizardType"), t("dnsFullName"), t("dnsRelative"), t("dnsValue")]}
        rows={[["TXT", ownership.record.fqdn, ownership.record.relative_name ?? "—", providerRecord(ownership.record, provider).value]]}/>
      <div class="actions">
        <Button variant="secondary" disabled={busy} onclick={()=>act(()=>copy(ownership!.record.fqdn))}>{t("dnsCopyFull")}</Button>
        {#if ownership.record.relative_name}
          <Button variant="secondary" disabled={busy} onclick={()=>act(()=>copy(ownership!.record.relative_name!))}>{t("dnsCopyRelative")}</Button>
        {/if}
        <Button variant="secondary" disabled={busy} onclick={()=>act(()=>copy(providerRecord(ownership!.record, provider).value))}>{t("dnsCopyValue")}</Button>
      </div>
      <Button disabled={busy} onclick={()=>act(checkOwnership)}>{t("dnsVerifyOwnership")}</Button>
      {#if ownershipStatus}<p role="status">{t("dns_" + ownershipStatus)}</p>{/if}
      {#if ownership.verified_at}<p>{t("dnsLastOwnership")} {new Date(ownership.verified_at * 1000).toLocaleString(lang)}</p>{/if}
    {:else}
      <Button variant="secondary" disabled={busy} onclick={()=>act(async()=>{plan.ownership = await api(endpoint + "/ownership", "POST");})}>{t("dnsShowProof")}</Button>
    {/if}
  </section>
  <details class="diagnostics">
    <summary><span class="diagnostics-heading"><HeadingLabel icon="monitor" text={t("dnsDiagnosticsHeading")}/></span></summary>
  <section class="record" aria-label={t("inboundListener")}>
    <h2><HeadingLabel icon="connections" text={t("inboundListener")}/></h2>
    {#each inboundGuidance(plan.inbound_smtp, t) as line}
      <p>{line}</p>
    {/each}
    <Button variant="secondary" disabled={busy} onclick={() => act(inspectMx)}>{t("dnsInspectMx")}</Button>
    {#if mx}
      {@const result = publishedMxResult(mx, t)}
      {#if result.records.length}
        <DnsResultTable label={t("dnsPublishedMx")} headers={[t("dnsPriority"), t("dnsHost")]} rows={result.records}/>
      {/if}
      <p role="status">{result.note}</p>
    {/if}
  </section>
  {#each clientServices as service}
    <section class="record" aria-label={t(service)}>
      <h2><HeadingLabel icon={service === "imap" ? "mailbox" : "send"} text={t(service)}/></h2>
      {#each plan.client_listeners[service] as listener}
        <p>{[
          t("inboundPort").replace("{port}", String(listener.port)),
          t(listener.implicit_tls ? "clientTls" : "clientStarttls"),
          ...(listener.loopback ? [t("clientLoopback")] : []),
        ].join(" · ")}</p>
      {:else}
        <p>{t("clientDisabled")}</p>
      {/each}
    </section>
  {/each}
  {#if serverAdmin && plan.delivery_mode === "relay"}
    <div class="actions"><Button variant="secondary" disabled={busy} onclick={() => act(testRelay)}>{t("testRelay")}</Button></div>
    {#if relayPassed}<p role="status">{t("relayTestPassed")}</p>{/if}
  {/if}
  {#each policyKinds as kind}
    {@const inspection = kind === "spf" ? spf : policy}
    {@const proposed = policyRecord(plan, kind, inspection)}
    <section class="record" aria-label={t(kind + "Title")}>
      <h2><HeadingLabel icon={kind === "spf" ? "rules" : "security"} text={t(kind + "Title")}/></h2>
      {#if kind === "spf" && plan.delivery_mode === "relay"}
        <p>{t("spfRelay")}</p>
      {:else if kind === "spf" && serviceSpf(plan)}
        <p>{t("serviceSpfHelp")} <Button variant="plain" icon="copy" onclick={() => copy(serviceSpf(plan)!)}>{serviceSpf(plan)}</Button></p>
      {:else if kind === "spf" && addresses.length}
        <label
          ><input
            type="checkbox"
            checked={directOnly}
            disabled={busy}
            onchange={(e) => {
              confirmSenders(domainId,plan,e.currentTarget.checked);
              spf = null;
            }}
          />
          {t("spfDirect")} <code>{addresses.join(", ")}</code></label
        >
      {/if}
      <Button
        variant="secondary"
        disabled={busy}
        onclick={() => act(() => inspectPolicy(kind))}
        >{t(kind + "Check")}</Button
      >
      {#if inspection}
        <div role="status">{t(kind === "spf" && serviceSpf(plan) && inspection.state === "published" && !hasServiceInclude(inspection.values[0],serviceSpf(plan)!) ? "dns_includeMissing" : kind + "_" + inspection.state)}</div>
        <DnsResultTable label={t(kind + "Title")} headers={[t("wizardType"), t("dnsFullName"), t("dnsValue")]}
          rows={(inspection.values.length ? inspection.values : ["—"]).map(value => ["TXT", inspection.owner, value])}/>
        {#if proposed}
          {@const entry = providerRecord(proposed, provider)}
          <div class="policy-result">
            <span>{t("dnsRelative")} <code>{entry.relative_name || t("dnsLeaveEmpty")}</code></span>
            <span>{t("dnsValue")} <code>{entry.value}</code></span>
            <span>{t("dnsTtlSeconds")} <code>{plan.ttl_seconds}</code></span>
          </div>
          <div class="actions">
            <Button variant="plain" onclick={() => copy(entry.fqdn)}
              >{t("dnsCopyFull")}</Button
            >
            {#if entry.relative_name}<Button variant="plain" onclick={() => copy(entry.relative_name!)}>{t("dnsCopyRelative")}</Button>{/if}
            <Button
              variant="plain"
              onclick={() => copy(entry.value)}
              >{t("dnsCopyValue")}</Button
            >
          </div>
        {/if}
      {/if}
    </section>
  {/each}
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
  </details>
  {#if notice}<p role="status">{t(notice)}</p>{/if}
</div>

<style>
  .dns-layout, .server-panel, .records-panel { display: grid; min-width: 0; }
  .dns-layout { gap: var(--space-xl); }
  .server-panel, .records-panel { gap: var(--space-md); }
  .records-panel { border-top: var(--size-border) solid var(--color-divider); padding-top: var(--space-lg); }
  .settings-heading { justify-content: space-between; }
  .settings-heading p { margin: 0; color: var(--color-text-secondary); font-size: var(--text-caption-size); }
  .form-actions, .export-actions { justify-content: flex-end; }
  .settings-heading { display: flex; flex-wrap: wrap; align-items: baseline; gap: var(--space-sm); }
  .settings-heading span { color: var(--color-text-secondary); overflow-wrap: anywhere; }
  form { display: grid; gap: var(--space-md); }
  .diagnostics-heading { display: inline-flex; vertical-align: middle; max-width: 100%; }
  .diagnostics { border-block-start: var(--size-border) solid var(--color-divider); }
  .missing-status {
    display: inline-grid;
    place-items: center;
    min-width: var(--space-xl);
    min-height: var(--space-xl);
    padding: 0;
    border-radius: 50%;
    background: var(--color-warning-soft);
    color: var(--color-warning);
  }
  .missing-status { border: 0; cursor: pointer; font: inherit; font-weight: bold; }
  summary { cursor: pointer; padding-block: var(--space-md); font-weight: 600; }

  .record {
    min-width: 0;
    padding-block: var(--space-md);
    border-top: var(--size-border) solid var(--color-border);
    display: grid;
    gap: var(--space-sm);
  }
  .policy-result {
    display: flex;
    align-items: baseline;
    gap: var(--space-md);
    min-width: 0;
    overflow-x: auto;
    padding: var(--space-sm) var(--space-md);
    border-radius: var(--radius-md);
    background: var(--color-surface);
    white-space: nowrap;
  }
  .policy-result > * { flex: none; }
  h2 {
    margin: 0;
    font-size: var(--text-callout-size);
  }
</style>
