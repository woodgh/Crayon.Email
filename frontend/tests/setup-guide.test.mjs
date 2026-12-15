import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { suggestedMailHost, sharedSpfRow, zoneExportIssues, overviewDnsRows, overviewPolicyRows, wizardPolicyRows, copyRecords, inboundGuidance, providerRecord, setupGuide } from "../src/domains/setupGuide.ts";

test("the handoff uses the selected language, zone ownership and inspected policies", () => {
  const ko = JSON.parse(readFileSync(new URL("../src/locales/ko.json", import.meta.url)));
  const translate = key => { assert.ok(ko[key], key); return ko[key]; };
  const plan = {
    ttl_seconds: 7200, domain: "tenant.example", settings: {hostname:"mail.shared.example"},
    records: [
      {kind:"A", fqdn:"mail.shared.example.", relative_name:null, value:"203.0.113.10", priority:null},
      {kind:"MX", fqdn:"tenant.example.", relative_name:"@", value:"mail.shared.example.", priority:0},
    ],
  };
  const policies = {
    spf: {owner:"tenant.example.", state:"missing", suggestion:"v=spf1 mx -all", values:[]},
    dmarc: {owner:"_dmarc.example.", state:"parent", suggestion:null, values:["unrelated TXT", "v=DMARC1; p=reject", "v=DMARC1; p=none\nextra"]},
  };
  const guide = setupGuide(plan, "Cloudflare", policies, translate);
  for (const value of [ko.dnsExternal, ko.dnsGuideCloudflare, ko.dmarc_parent,
      ko.dnsPurposeMX, ko.dnsTtlSeconds + " · 7200", ko.dnsPriority + " · 0", ko.dnsRelative + " · @", "TXT\n" + ko.dnsValue + " · v=spf1 mx -all",
      "_dmarc.example.", "203.0.113.10 → mail.shared.example"]) assert.ok(guide.includes(value), value);
  assert.ok(guide.includes(ko.dnsObservedTxt + " · v=DMARC1; p=reject"));
  assert.ok(!guide.includes("extra"));
  assert.ok(!guide.includes("unrelated TXT"));
  assert.ok(setupGuide({...plan, active:false}, "Generic", policies, translate).includes(ko.domainAccountsDisabled));
  assert.ok(!setupGuide({...plan, active:true}, "Generic", policies, translate).includes(ko.domainAccountsDisabled));
  const relayGuide = setupGuide({...plan, delivery_mode:"relay"}, "Generic", policies, translate);
  assert.ok(relayGuide.includes(ko.spfRelay));
  assert.ok(!relayGuide.includes("v=spf1 mx -all"));
  const unchecked = setupGuide(plan, "Generic", {spf:null, dmarc:null}, translate);
  assert.ok(unchecked.includes(ko.dmarcTitle + "\n" + ko.dns_pending));
  assert.ok(!unchecked.includes("v=spf1"));
  assert.equal(setupGuide({...plan,settings:null}, "Generic", policies, translate), "");
});

test("Route 53 console values preserve DNS bytes and combine MX priority", () => {
  const mx = {kind:"MX", fqdn:"example.org.", relative_name:"@", priority:0, value:"mail.example.org."};
  assert.deepEqual(providerRecord(mx, "Route53"), {...mx, relative_name:"", priority:null, value:"0 mail.example.org."});
  assert.deepEqual(providerRecord(mx, "Generic"), mx);
  assert.equal(providerRecord(mx, "Porkbun").relative_name, "");
  const row = {...mx, kind:"TXT", priority:null, relative_name:"selector._domainkey"};
  const txt = value => providerRecord({...row,value}, "Route53").value;
  assert.equal(txt("x".repeat(255)), '"' + "x".repeat(255) + '"');
  assert.equal(txt("x".repeat(254) + "é"), '"' + "x".repeat(254) + '\\303" "\\251"');
  assert.equal(txt('a"b'), '"a\\"b"');
  assert.equal(txt(""), '""');
});

test("copy all includes only actionable policy suggestions for the configured domain and route", () => {
  const plan = {domain:"example.org",records:[]};
  const spf = {state:"missing",owner:"example.org.",suggestion:"v=spf1 mx -all"};
  const dmarc = {state:"missing",owner:"_dmarc.example.org.",suggestion:"v=DMARC1; p=none"};
  assert.equal(copyRecords(plan,"Route53",{spf,dmarc}), 'TXT\texample.org.\t\t"v=spf1 mx -all"\nTXT\t_dmarc.example.org.\t\t"v=DMARC1; p=none"');
  assert.equal(copyRecords({...plan,delivery_mode:"relay"},"Generic",{spf,dmarc:null}), "");
  for (const state of ["parent","published","review","duplicate","unreachable"])
    assert.equal(copyRecords(plan,"Generic",{spf:null,dmarc:{...dmarc,state}}),"");
  assert.equal(copyRecords(plan,"Generic",{spf:null,dmarc:{...dmarc,owner:"_dmarc.org."}}),"");
});

test("a requested domain ownership record is exported using the provider's TXT format", () => {
  const en = JSON.parse(readFileSync(new URL("../src/locales/en.json", import.meta.url)));
  const record = {kind:"TXT", fqdn:"_rmail-verify.tenant.example.", relative_name:"_rmail-verify",
    value:"rmail-verification=abc", priority:null};
  const plan = {domain:"tenant.example", ttl_seconds:3600, settings:{hostname:"mail.tenant.example"},
    records:[], ownership:{record,verified_at:null}};
  const policies = {spf:null, dmarc:null};
  const guide = setupGuide(plan, "Route53", policies, key => en[key]);
  assert.ok(guide.includes(en.dnsOwnershipHelp));
  assert.ok(!guide.includes(en.dnsPurposeTXT));
  assert.ok(guide.includes(en.dnsValue + ' · "rmail-verification=abc"'));
  assert.equal(copyRecords(plan, "Route53", policies), 'TXT\t_rmail-verify.tenant.example.\t\t"rmail-verification=abc"');
  assert.equal(copyRecords({...plan, ownership:undefined}, "Route53", policies), "");
});

test("the guide distinguishes an unchecked MX lookup, missing records, lookup failure and null MX", () => {
  const en = JSON.parse(readFileSync(new URL("../src/locales/en.json", import.meta.url)));
  const plan = {domain:"example.org", settings:{hostname:"mail.example.org"}, records:[]};
  const guide = mx => setupGuide(plan, "Generic", {spf:null, dmarc:null}, key => en[key], mx);
  assert.ok(!guide(null).includes(en.dnsPublishedMx));
  for (const state of ["missing", "unreachable"]) {
    assert.ok(guide({state}).includes(en.dnsPublishedMx + "\n" + en["dns_" + state]));
  }
  assert.ok(guide({state:"published", records:[[0,"."]]}).includes("Priority 0 · .\n" + en.dnsNoInboundMx));
  const published = records => guide({state:"published", records});
  assert.ok(published([[20,"backup."],[5,"mail."]]).includes(en.dnsFirstMx.replace("{hosts}", "mail.")));
  assert.ok(published([[20,"backup."],[5,"mail."],[5,"MAIL."],[5,"peer."]]).includes(en.dnsEqualMx.replace("{hosts}", "mail., peer.")));
  for (const records of [[[1,"."]], [[0,"."],[10,"mail."]]]) {
    assert.ok(published(records).includes(en.dnsInvalidNullMx));
    assert.ok(!published(records).includes(en.dnsNoInboundMx));
  }
});


test("inbound guidance distinguishes the public MX port from a custom listener", () => {
  const ko = JSON.parse(readFileSync(new URL("../src/locales/ko.json", import.meta.url)));
  const lines = listener => inboundGuidance(listener, key => ko[key]);
  const custom = {port:2525, loopback:false};
  const guidance = ko.inboundMxPort.replace("{port}", "2525");
  assert.deepEqual(lines(custom), [ko.inboundPort.replace("{port}", "2525"), guidance, ko.inboundUnverified]);
  assert.deepEqual(lines(null), [ko.clientDisabled, ko.inboundUnverified]);
  assert.equal(lines({port:25, loopback:true})[0], ko.inboundPort.replace("{port}", "25") + " · " + ko.clientLoopback);
  assert.equal(lines({port:25, loopback:false}).length, 2);
  const guide = setupGuide({domain:"example.org", settings:{hostname:"mail.example.org"}, inbound_smtp:custom, records:[]},
    "Generic", {spf:null, dmarc:null}, key => ko[key]);
  assert.ok(guide.includes(guidance));
});

test("DNS handoff includes only checks for the exported record values", () => {
  const strings = JSON.parse(readFileSync(new URL("../src/locales/ko.json", import.meta.url)));
  const a = {kind:"A", fqdn:"mail.example.org.", relative_name:"mail", priority:null, value:"8.8.8.8"};
  const mx = {kind:"MX", fqdn:"example.org.", relative_name:"@", priority:10, value:a.fqdn};
  const plan = {domain:"example.org", settings:{hostname:"mail.example.org"}, records:[a,mx]};
  const checked_at = 1800000000;
  const guide = setupGuide(plan, "Route53", {spf:null, dmarc:null}, key=>strings[key], null, {
    locale:"ko", results:[
      {record:{...a,value:"1.1.1.1"},status:"verified",checked_at},
      {record:{...mx,priority:20},status:"invalid",checked_at},
      {record:mx,status:"unreachable",checked_at},
    ],
  });
  assert.ok(guide.includes(strings.dns_unreachable));
  assert.ok(!guide.includes(strings.dns_verified));
  assert.ok(!guide.includes(strings.dns_invalid));
  assert.ok(guide.includes(strings.dnsLastChecked + " · " + new Date(checked_at * 1000).toLocaleString("ko")));
});

test("wizard distinguishes missing SPF suggestions from published TXT records", () => {
  const plan = {domain:"tenant.example", delivery_mode:"direct_mx"};
  const spf = {owner:"tenant.example.", state:"missing", suggestion:"v=spf1 mx -all", values:[]};
  const rows = policy => wizardPolicyRows(plan,{spf:policy,dmarc:null});
  assert.equal(rows(spf)[0].status,"missing");
  const published = {...spf,state:"published",suggestion:null,values:["v=spf1 mx ~all"]};
  assert.equal(rows(published)[0].status,"published");
  assert.equal(rows(published)[0].value,published.values[0]);
  assert.deepEqual(rows({...published,state:"duplicate"}),[]);
});

test("hosted SPF guidance distinguishes published records from an active service include", () => {
  const plan = {domain:"tenant.example", service_dns:{domain:"operator.example",mx:"mail.operator.example"}};
  const rows = value => wizardPolicyRows(plan, {spf:{owner:"tenant.example.",state:"published",values:[value]}, dmarc:null});
  for (const value of ["v=spf1 -all", "v=spf1 -include:_spf.operator.example -all", "v=spf1 -all include:_spf.operator.example"]) {
    assert.equal(rows(value)[0].status, "includeMissing");
    assert.equal(rows(value)[0].value, value);
  }
  assert.equal(rows("v=spf1 +include:_SPF.Operator.Example ~all")[0].status, "published");
});

test("a fresh domain shows both policy rows even before SPF senders are confirmed", () => {
  const rows = overviewPolicyRows({domain:"test.app", records:[]}, {
    spf: {owner:"test.app.", state:"missing", suggestion:null, values:[]},
    dmarc: {owner:"_dmarc.test.app.", state:"missing", suggestion:"v=DMARC1; p=none", values:[]},
  });
  assert.deepEqual(rows.map(r => [r.policy, r.relative_name, r.value]), [
    ["spf", "@", ""], ["dmarc", "_dmarc", "v=DMARC1; p=none"],
  ]);
});

test("overview includes the base plan, ownership, SPF and DMARC during lookups", () => {
  const base = ["A", "AAAA", "MX", "TXT"].map(kind => ({kind}));
  const ownership = {kind:"TXT", relative_name:"_rmail-verify"};
  const rows = overviewDnsRows({domain:"test.app", records:base, ownership:{record:ownership}}, {});
  assert.deepEqual(rows.slice(0, 5), [...base, ownership]);
  assert.deepEqual(rows.slice(5).map(r => [r.policy,r.status]), [["spf","pending"],["dmarc","pending"]]);
});

test("zone downloads require SPF and an address for an in-zone MX host", () => {
  const plan = {domain:"ducky.build", settings:{hostname:"mail.ducky.build"}, records:[]};
  const spf = [{relative_name:"@", value:"v=spf1 include:_spf.example.org -all"}];
  assert.deepEqual(zoneExportIssues(plan, []), ["dnsExportNeedsSpf", "dnsExportNeedsAddress"]);
  assert.deepEqual(zoneExportIssues({...plan, records:[{kind:"AAAA", fqdn:"mail.ducky.build."}]}, spf), []);
  assert.deepEqual(zoneExportIssues({...plan, settings:{hostname:"mail.shared.example"}}, spf), []);
});

test("operator SPF is a separate _spf row and the apex needs no self-include", () => {
  const plan = {domain:"crayon.email", service_dns:{domain:"crayon.email"}};
  const value = "v=spf1 ip4:115.68.220.120 -all";
  const apex = {owner:"crayon.email.", state:"published", values:[value], suggestion:null};
  const shared = {owner:"_spf.crayon.email.", state:"missing", values:[], suggestion:value};
  assert.equal(wizardPolicyRows(plan, {spf:apex, dmarc:null})[0].status, "published");
  assert.equal(sharedSpfRow(plan, shared).relative_name, "_spf");
  assert.equal(sharedSpfRow(plan, shared).value, value);
  assert.equal(sharedSpfRow(plan, undefined), null);
});

test("existing tenant defaults without addresses pick up the shared MX on generation", () => {
  const plan = {domain:"ducky.build", settings:{hostname:"mail.ducky.build"}, service_dns:{domain:"crayon.email", mx:"mail.crayon.email"}};
  assert.equal(suggestedMailHost(plan, false), "mail.crayon.email");
  assert.equal(suggestedMailHost(plan, true), "mail.ducky.build");
  assert.equal(suggestedMailHost({...plan, settings:{...plan.settings, ipv4:"192.0.2.1"}}, false), "mail.ducky.build");
  assert.equal(suggestedMailHost({...plan, settings:{hostname:"custom.ducky.build"}}, false), "custom.ducky.build");
});
