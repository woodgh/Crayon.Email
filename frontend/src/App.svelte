<script lang="ts">
  import RegisteredUsers from "./pages/RegisteredUsers.svelte";
  import ServiceDnsSettings from "./pages/ServiceDnsSettings.svelte";
  import DatabaseStorage from "./pages/DatabaseStorage.svelte";
  import MailBackup from "./pages/MailBackup.svelte";
  import Contacts from "./pages/Contacts.svelte";
  import HeadingLabel from "./design/Widgets/HeadingLabel.svelte";
  import PageTitle from "./design/Widgets/PageTitle.svelte";
  import { serviceSpf, policyKinds, policyRecord, hasServiceInclude } from "./domains/setupGuide";
  import DnsConfiguration from "./domains/DnsConfiguration.svelte";
  import Records from "./domains/WizardRecords.svelte";
  import {isConfirmed, spfConfirmations} from "./domains/spfConfirmation";
  import {wizardPolicyRows, type Policy, type Plan as DnsPlan } from "./domains/setupGuide";
  import MailQueue, { readQueue, type QueuePage } from "./pages/MailQueue.svelte";
  import type {DailyTraffic} from "./design/Widgets/TrafficTable.svelte";
  import MonthlyForwarding, {type MonthlyUsage} from "./domains/MonthlyForwarding.svelte";
  import Card from "./design/DesignCard.svelte";
  import TrafficPanel from "./design/Widgets/TrafficPanel.svelte";
  import {setPageTitle} from "./design/Widgets/pageTitle";
  import PasswordRule from "./design/Widgets/PasswordRule.svelte";
  import SignUpForm from "./auth/SignUpForm.svelte";
  import SsoSettings from "./pages/SsoSettings.svelte";
  import SsoButtons from "./auth/SsoButtons.svelte";
  import SideBar from "./design/Widgets/SideBar.svelte";
  import DomainDropdown from "./domains/DomainDropdown.svelte";
  import AuthPanel from "./design/Widgets/AuthPanel.svelte";
  import DesignIcon, { type IconName } from "./design/DesignIcon.svelte";
  import AuditLog, {readAudit,type AuditPage} from "./pages/AuditLog.svelte";
  import Overview from "./pages/Overview.svelte";
  import SystemStatus from "./pages/SystemStatus.svelte";

  import SenderRules, {readRules, thresholdPath, type RulePage} from "./domains/SenderRules.svelte";
  import Administrators, {readAdmins, type AdminPage} from "./domains/Administrators.svelte";
  import Aliases from "./domains/Aliases.svelte";
  import { readAliasDirectory, readAccounts, type Account, type Domain, type DomainSummary, type Page } from "./services/domain-directory";
  import DomainList from "./domains/DomainList.svelte";
  import DomainSection from "./domains/DomainSection.svelte";
  import DomainNameField from "./domains/DomainNameField.svelte";
  import DomainWizard from "./domains/DomainWizard.svelte";
  import DomainOverview from "./domains/DomainOverview.svelte";
  import DomainSearch from "./domains/DomainSearch.svelte";
  import DomainHeader from "./domains/DomainHeader.svelte";
  import type { DomainTool } from "./domains/domain-tools";
  import AllAccounts from "./domains/AllAccounts.svelte";
  import AccountTable from "./domains/AccountTable.svelte";
  import Dialog from "./design/DesignDialog.svelte";
  import AccountSecurity from "./pages/AccountSecurity.svelte";
  import Limits, {type LimitsView,type Usage} from "./pages/Limits.svelte";
  import AdminMailbox, { adminFolders } from "./mailbox/AdminMailbox.svelte";
  import Mailbox from "./mailbox/Mailbox.svelte";
  import { takeSetupToken } from "./services/setup-token";
  import { onMount, untrack } from "svelte";
  import Button from "./design/DesignButton.svelte";
  import Field from "./design/DesignTextField.svelte";
  import Password from "./design/DesignPasswordField.svelte";
  import Dropdown from "./design/DesignDropdownButton.svelte";
  import { api, ApiError } from "./services/api";
  import { chooseLocale, translate } from "./services/language";
  import { loadTheme, selectTheme, themes } from "./services/theme";
  let theme = $state(loadTheme());
  let composing=$state(false);
  let sidebarOpen = $state(true);
  /** 사이드바 도메인 선택에 보이는 도메인(첫 페이지). */
  let scopeDomainsLoaded = $state(false);
  let scopeDomains = $state<DomainSummary[]>([]);
  let passwordChanged=$state(false);
  let setupToken = $state(takeSetupToken() ?? "");
  let promptForToken = $state(false);
  const modules = import.meta.glob<Record<string, string>>("./locales/*.json", {
    eager: true,
    import: "default",
  });
  const resources = Object.fromEntries(
    Object.entries(modules).map(([p, v]) => [
      p.split("/").pop()!.slice(0, -5),
      v,
    ]),
  );
  const tags = Object.keys(resources);
  const names = tags.map((value) => ({
    value,
    name:
      new Intl.DisplayNames([value], { type: "language" }).of(value) ?? value,
  }));
  type Screen =
    | "backups"
    | "domainDetail"
    | "loading"
    | "setup"
    | "login"
    | "signup"
    | "invite"
    | "security"
    | "appearance"
    | "language"
    | "settings"
    | "limits"
    | "audit"
    | "users"
    | "storage"
    | "applications"
    | "system"
    | "overview"
    | "queue"
    | "domainTraffic"
    | "serverRules"
    | "senderRules"
    | "administrators"
    | "aliases"
    | "dns"
    | "domains"
    | "domain"
    | "accounts"
    | "allAccounts"
    | "account"
    | "contacts"
    | "mailbox"
    | "failed";
  let currentTitle=$state("");
  setPageTitle({placement:()=>!roles?"page":screen==="domainDetail"?"section":"header",show:title=>currentTitle=title});
  let screen = $state<Screen>("loading"),
    lang = $state(chooseLocale(tags, null, navigator.languages, "en")),
    serverLang = "en",
    chosenBeforeLogin = false,
    pref = $state<string | null>(null);
  let roles = $state<{ login: string; server_admin: boolean; domain_admin: boolean; has_mailbox: boolean; client_mail_only: boolean; tenant: boolean } | null>(
    null,
  );
  let login = $state(""),
    password = $state(""),
    name = $state(""),
    newPassword = $state(""),
    busy = $state(false),
    error = $state("");
  let domains = $state<DomainSummary[]>([]),
    accounts = $state<Account[]>([]),
    selected = $state<Domain | null>(null),
    next = $state<number | null>(null);
  const t = (key: string) => translate(resources, lang, key);
  $effect(() => {
    document.documentElement.lang = lang;
    document.title = t("product");
  });
  async function act(fn: () => Promise<void>) {
    if (busy) return;
    busy = true;
    error = "";
    try {
      await fn();
    } catch (e) {
      if (e instanceof ApiError && e.status === 401 && roles) {
        roles = null;
        screen = "login";
        password = "";
      }
      const code = e instanceof ApiError ? e.code : "network";
      error = code in resources.en ? code : "error";
      if (screen === "loading") screen = "failed";
    } finally {
      busy = false;
    }
  }
  let wizard = $state(false);
  /** 도메인을 관리하는 계정(서버 관리자, 도메인 관리자, 가입한 개인 계정). 도메인이 없으면 메일 계정·메일함을 열 곳이 없다. */
  const managesDomains = $derived(!!roles && (roles.server_admin || roles.domain_admin || roles.tenant));
  /** 도메인을 새로 추가할 수 있는 계정: 서버 관리자와 가입한 개인 계정. */
  const addsDomains = $derived(!!roles && (roles.server_admin || roles.tenant));
  /** 로그인 화면에 가입 단추를 보일지. 서버 관리자가 가입을 허용했을 때만 켜진다. */
  let signupOpen = $state(false);
  $effect(() => {
    if (screen !== "login") return;
    untrack(() => void api<{ open: boolean }>("signup").then((r) => (signupOpen = r.open), () => (signupOpen = false)));
  });
  async function loadDomains(more = false) {
    const page = await api<Page<DomainSummary>>(
      "domains" + (more ? "?after=" + next : ""),
    );
    domains = more ? [...domains, ...page.items] : page.items;
    scopeDomains = domains;
    scopeDomainsLoaded = true;
    next = page.next;
    name = "";
    selected = domains.find(domain => domain.id === selected?.id) ?? domains[0] ?? null;
    screen = "domains";
  }
  let auditPage = $state<AuditPage|null>(null);
  async function loadAudit() {
    auditPage = await readAudit();
    screen = "audit";
  }
  let queuePage=$state<QueuePage|null>(null);
  async function loadQueue() {
    queuePage=await readQueue();
    screen="queue";
  }
  let trafficDays = $state<DailyTraffic[]>([]);
  let forwardingMonths = $state<MonthlyUsage[]>([]);
  async function loadTraffic(domain: Domain) {
    const base = "domains/" + domain.id;
    [trafficDays, forwardingMonths] = await Promise.all([api<DailyTraffic[]>(base + "/traffic?days=366"), api<MonthlyUsage[]>(base + "/forwarding-usage")]);
    selected = domain;
    screen = "domainTraffic";
  }
  let personalRulesSelected = $state(false);
  let rulePage=$state<RulePage|null>(null);
  let ruleThreshold = $state<number|null>(null);
  async function loadRules(domain:Domain|null|"server"){
    const scope = domain === "server" ? domain : domain?.id ?? null;
    [rulePage, ruleThreshold] = await Promise.all([
      readRules(scope),
      api<number|null>(thresholdPath(scope)),
    ]);
    selected=domain === "server" ? null : domain;
    screen=domain === "server" ? "serverRules" : "senderRules";
  }
  let adminPage=$state<AdminPage|null>(null);
  async function loadAdmins(domain:Domain) {
    adminPage=await readAdmins(domain.id);
    selected=domain;
    screen="administrators";
  }
  let aliasDirectory=$state<Awaited<ReturnType<typeof readAliasDirectory>>|null>(null);
  async function loadAliases(d:Domain) {
    aliasDirectory=await readAliasDirectory(d.id);
    selected=d;screen="aliases";
  }
  let limitsView=$state<LimitsView|null>(null);
  async function loadLimits(scope:"domains"|"accounts",id:number,name:string) {
    const endpoint=scope+"/"+id+"/quota";
    limitsView={endpoint,name,domain:scope==="domains",usage:await api<Usage>(endpoint)};
    screen="limits";
  }
  let recordsRevision = $state(0);
  async function loadDnsRecords(domainId: number) {
    const base = "domains/" + domainId + "/dns";
    const plan = await api<DnsPlan>(base);
    const direct = !plan.service_dns && isConfirmed($spfConfirmations, domainId, plan);
    const senders = direct ? plan.records.filter(r => r.kind === "A" || r.kind === "AAAA").map(r => r.value) : [];
    function inspect(kind: typeof policyKinds[number]) {
      return api<Policy>(base + "/" + kind, "POST", kind === "spf" ? {direct_senders: senders} : undefined);
    }
    const [spf, dmarc] = await Promise.all(policyKinds.map(inspect));
    const policies = $state({spf, dmarc});
    async function recheck(kind: typeof policyKinds[number]) {
      policies[kind] = await inspect(kind);
    }
    const snapshot = plan.verification;
    const checked = snapshot && snapshot.results.length === plan.records.length
      ? plan.records.map((record, i) => ({record, checked_at: snapshot.checked_at, ...snapshot.results[i]})) : [];
    return {plan, policies, recheck, include: serviceSpf(plan), checked};
  }
  let dnsPlan=$state<DnsPlan|null>(null);
  async function loadDns(domain:Domain) {
    dnsPlan=await api<DnsPlan>("domains/"+domain.id+"/dns");
    selected=domain;screen="dns";
  }
  async function loadAccounts(d: Domain, more = false) {
    const page = await readAccounts(d.id, more ? next : null);
    accounts = more ? [...accounts, ...page.items] : page.items;
    next = page.next;
    selected = d;
    name = "";
    newPassword = "";
    screen = "accounts";
  }
  type PageLocation = { screen: Screen; domainId?: number; accountId?: number; folderId?: number };
  let folderId = $state<number | undefined>();

  function rememberPage() {
    const location: PageLocation | null = roles ? {
      screen,
      domainId: selected?.id,
      accountId: screen === "limits" && limitsView && !limitsView.domain
        ? Number(limitsView.endpoint.split("/")[1]) : undefined,
      folderId: screen === "mailbox" ? folderId : undefined,
    } : null;
    history.replaceState({ ...history.state, mailPage: location }, "");
  }

  $effect(() => {
    if (!busy && screen !== "loading" && screen !== "failed") rememberPage();
  });

  async function restorePage(page: PageLocation) {
    if (!roles) return false;
    const target = page.screen;
    if (target === "mailbox" && roles.has_mailbox && !domainMail) { folderId = page.folderId; go(target); return true; }
    if (target === "queue") {
      selected = scopeDomains.find(domain => domain.id === page.domainId) ?? scopeDomains[0] ?? null;
      await loadQueue();
      return true;
    }
    if (target === "audit") { await loadAudit(); return true; }
    if (target === "contacts") {
      if (page.domainId && managesDomains) {
        selected = scopeDomains.find(domain => domain.id === page.domainId) ?? null;
        if (!selected) {
          await loadDomains();
          while (next !== null && !domains.some(domain => domain.id === page.domainId)) await loadDomains(true);
          selected = domains.find(domain => domain.id === page.domainId) ?? domains[0] ?? null;
        }
      }
      if (!selected) return false;
      go("contacts");
      return true;
    }
    if (target === "backups") { go(target); return true; }
    if (target === "settings") { go("appearance"); return true; }
    if (target === "appearance" || target === "language" || target === "security") { go(target); return true; }
    if (roles.server_admin) {
      if (target === "limits" && !page.domainId) { limitsView = null; go("limits"); return true; }
      if (target === "serverRules") { go("overview"); return true; }
      if (target === "users" || target === "storage" || target === "applications" || target === "system") { go(target); return true; }
    }
    if (target === "senderRules" && !page.domainId) { await openSpam(); return true; }
    if (!(roles.server_admin || roles.domain_admin || roles.tenant) || !(sectionScreens.domains.includes(target) || (target === "mailbox" && domainMail))) return false;
    await loadDomains();
    if (target === "domain" && roles.server_admin) { go(target); return true; }
    if (!page.domainId || target === "domains") return true;
    while (next !== null && !domains.some(d => d.id === page.domainId)) await loadDomains(true);
    const domain = domains.find(d => d.id === page.domainId);
    if (!domain) return true;
    selected = domain;
    switch (target) {
      case "mailbox": await openPersonalMailbox(); break;
      case "accounts": case "account":
        await loadAccounts(domain);
        if (target === "account") go(target);
        break;
      case "limits":
        if (page.accountId) {
          await loadAccounts(domain);
          while (next !== null && !accounts.some(a => a.id === page.accountId)) await loadAccounts(domain, true);
          const account = accounts.find(a => a.id === page.accountId);
          if (account) await loadLimits("accounts", account.id, account.address);
        } else if (roles.server_admin) await loadLimits("domains", domain.id, domain.name);
        else go("domainDetail");
        break;
      case "aliases": await loadAliases(domain); break;
      case "domainTraffic": await loadTraffic(domain); break;
      case "dns": await loadDns(domain); break;
      case "senderRules": await loadRules(domain); break;
      case "administrators":
        if (roles.server_admin) await loadAdmins(domain);
        else go("domainDetail");
        break;
      default: go("domainDetail");
    }
    return true;
  }

  async function enter(page?: PageLocation) {
    selected = null;
    contactLists = {};
    scopeDomainsLoaded = false;
    scopeDomains = [];
    mailDomain = "";
    mailInitial = undefined;
    mailView = undefined;
    folderId = undefined;
    roles = await api("session");
    pref = (await api<{ locale: string | null }>("preferences/language"))
      .locale;
    lang = chooseLocale(tags, pref, navigator.languages, serverLang);
    if (roles?.server_admin || roles?.domain_admin || roles?.tenant) {
      try {
        scopeDomains = (await api<Page<DomainSummary>>("domains")).items;
        selected = scopeDomains.find(domain => domain.id === page?.domainId) ?? scopeDomains[0] ?? null;
        scopeDomainsLoaded = true;
      } catch {
        scopeDomains = [];
      }
    }
    if (page && await restorePage(page)) return;
    if (roles?.server_admin) screen = "overview";
    else if (roles?.domain_admin || roles?.tenant) screen = "overview";
    else screen = "mailbox";
  }
  let inviteToken = $state("");
  let inviteDomain = $state("");
  async function acceptInvite() {
    const result = await api<{address: string}>("mailbox-invites/redeem", "POST", {
      token: inviteToken, local: name, password: newPassword,
    });
    inviteToken = "";
    history.replaceState(null, "", location.pathname);
    login = result.address;
    go("login");
  }
  async function initialize() {
    screen = "loading";
    // SSO가 실패하면 서버가 /?sso_error=코드 로 돌려보낸다. 알림으로 보이고 주소에서는 지운다.
    const ssoError = new URLSearchParams(location.search).get("sso_error");
    if (ssoError) history.replaceState(null, "", location.pathname);
    const setup = await api<{
      setup_required: boolean;
      setup_token_required?: boolean;
      default_locale: string;
    }>("setup");
    serverLang = setup.default_locale;
    lang = chooseLocale(tags, null, navigator.languages, serverLang);
    if (setup.setup_required) {
      promptForToken = !!setup.setup_token_required && !setupToken;
      screen = "setup";
      return;
    }
    setupToken = "";
    inviteToken = new URLSearchParams(location.hash.slice(1)).get("invite") ?? "";
    if (inviteToken) {
      const result = await api<{domain: string}>("mailbox-invites/domain", "POST", { token: inviteToken });
      inviteDomain = result.domain;
      screen = "invite";
      return;
    }
    try {
      const navigation = performance.getEntriesByType("navigation")[0] as PerformanceNavigationTiming | undefined;
      await enter(navigation?.type === "reload" ? history.state?.mailPage : undefined);
    } catch (e) {
      if (e instanceof ApiError && e.status === 401) {
        roles = null;
        screen = "login";
        if (ssoError) error = ssoError in resources.en ? ssoError : "sso_failed";
      } else throw e;
    }
  }
  onMount(() => {
    function receiveSetupLink() {
      const token = takeSetupToken();
      if (!token || roles) return;
      setupToken = token;
      promptForToken = false;
      error = "";
    }
    function browserLanguageChanged() {
      if (roles ? pref !== null : chosenBeforeLogin) return;
      lang = chooseLocale(tags, null, navigator.languages, serverLang);
    }
    window.addEventListener("languagechange", browserLanguageChanged);
    window.addEventListener("hashchange", receiveSetupLink);
    void act(initialize);
    return () => {
      window.removeEventListener("languagechange", browserLanguageChanged);
      window.removeEventListener("hashchange", receiveSetupLink);
    };
  });
  async function submit() {
    if (screen === "setup" || screen === "login") {
      const chosen = lang;
      if (screen === "setup") {
        try {
          await api("setup", "POST", { login, password, locale: chosen, setup_token: setupToken.trim() || undefined });
          setupToken = "";
          serverLang = chosen;
        } catch (e) {
          if (e instanceof ApiError && e.status === 409) screen = "login";
          throw e;
        }
        screen = "login";
      }
      await api("session", "POST", { login, password });
      passwordChanged=false;
      password = "";
      login = "";
      if (chosenBeforeLogin)
        await api("preferences/language", "PUT", { locale: chosen });
      chosenBeforeLogin = false;
      await enter();
    } else if (screen === "domain") {
      const { id } = await api<{ id: number }>("domains", "POST", { name });
      const d = { id, name, active: true };
      await openDomainDetail(d);
      await loadAccounts(selected ?? d);
      screen = "account";
    } else if (screen === "account" && selected) {
      await api("domains/" + selected.id + "/accounts", "POST", {
        local: name,
        password: newPassword,
      });
      go("accounts");
      await loadAccounts(selected);
    }
  }
  async function language(value: string) {
    if (roles) {
      if (value) await api("preferences/language", "PUT", { locale: value });
      else await api("preferences/language", "DELETE");
      pref = value || null;
    } else {
      chosenBeforeLogin = true;
    }
    lang = chooseLocale(tags, value || null, navigator.languages, serverLang);
  }
  async function logout() {
    await api("session", "DELETE");
    await signedOut();
  }
  async function afterPasswordChange(){
    await signedOut();
    passwordChanged=true;
  }
  async function signedOut() {
    roles = null;
    folderId = undefined;
    rememberPage();
    pref = null;
    domains = [];
    accounts = [];
    aliasDirectory = null;
    limitsView = null;
    queuePage = null;
    selected = null;
    login = "";
    password = "";
    newPassword = "";
    await initialize();
  }
  function openModal(dialog: HTMLDialogElement) {
    dialog.showModal();
    return { destroy: () => dialog.close() };
  }
  function go(s: Screen) {
    error = "";
    name = "";
    newPassword = "";
    screen = s;
  }
  type Section = "contacts" | "spam" | "overview" | "domains" | "queue" | "audit" | "backups" | "users" | "storage" | "applications" | "system";
  const sectionScreens: Record<Section, Screen[]> = {
    overview: ["overview"],
    contacts: ["contacts"],
    spam: ["serverRules"],
    queue: ["queue"],
    audit: ["audit"],
    backups: ["backups"],
    users: ["users"],
    storage: ["storage"],
    applications: ["applications"],
    system: ["system"],
    domains: ["domains", "domainDetail", "domain", "account", "accounts", "allAccounts", "domainTraffic", "administrators", "aliases", "dns", "limits", "senderRules"],
  };
  let mailDomain = $state("");
  const domainMail = $derived(!!(roles?.server_admin || roles?.tenant));
  const scopeValue = $derived(screen === "mailbox" && domainMail ? mailDomain : selected ? String(selected.id) : "");
  const needsDomain = $derived(managesDomains && !scopeValue);
  const mailboxNeedsDomain = $derived(needsDomain && (domainMail || !roles?.has_mailbox));
  const navItems = $derived(
    ((roles?.server_admin ? ["overview", "domainOverview", "accounts", "dns", "mailbox", "contacts", "spam", "queue", "audit", "users", "storage", "applications", "system"]
      : roles?.tenant || roles?.domain_admin ? ["overview", "domainOverview", "accounts", "dns", "mailbox", "contacts", "spam", "queue", "audit"]
      : roles ? ["overview", "mailbox", "contacts", "spam", "queue", "audit"] : []) as (Section | "domainOverview" | "accounts" | "dns" | "limits" | "mailbox")[])
      .map((id) => ({
        id,
        dividerAfter: id === "audit" && !!roles?.server_admin,
        icon: id === "users" ? "accounts" as const : id === "storage" ? "limits" as const : id === "domainOverview" ? "overview" as const : id === "spam" ? "rules" as const : id === "system" ? "monitor" as const : id as IconName,
        text: t(
          id === "overview" ? "dashboardMenu"
            : id === "storage" ? "storageMenu"
            : id === "accounts" ? "accounts"
            : id === "mailbox" ? "mailbox"
            : id === "spam" ? "spamMenu"
            : id === "queue" ? "mailQueue"
            : id === "audit" ? "auditLogMenu"
            : id === "system" ? "overviewSystem"
            : id,
        ),
        disabledHint: (needsDomain || (id === "contacts" && !selected)) ? t("selectDomainHint") : undefined,
        disabled: id === "contacts" ? !selected : id === "mailbox" ? mailboxNeedsDomain : needsDomain && (id === "domainOverview" || id === "accounts" || id === "dns"),
        children: id === "mailbox" && (domainMail || !roles?.client_mail_only) && !mailboxNeedsDomain && (domainMail || roles?.has_mailbox) ? mailTree : undefined,
      })),
  );
  /** 사이드바 '메일함' 아래 줄. 서버 관리자는 전체 계정 아웃룩 메일함 폴더, 일반 사용자는 본인 메일함 기본 폴더를 보여 준다. */
  const mailTree = $derived([
    { id: "mailbox:compose", icon: "compose" as IconName, text: t("newMail") },
    ...(roles?.server_admin
      ? adminFolders.map((f) => ({ id: "mailbox:" + f.id, icon: f.icon as IconName, text: t("folder" + f.id) }))
      : [
          { id: "mailbox:Inbox", icon: "mailbox" as IconName, text: t("folderInbox") },
          { id: "mailbox:Sent", icon: "send" as IconName, text: t("folderSent") },
          { id: "mailbox:Drafts", icon: "audit" as IconName, text: t("folderDrafts") },
          { id: "mailbox:Archive", icon: "backups" as IconName, text: t("folderArchive") },
          { id: "mailbox:Spam", icon: "security" as IconName, text: t("folderSpam") },
          { id: "mailbox:Trash", icon: "trash" as IconName, text: t("folderTrash") },
        ]),
  ]);
  /** 메일함에서 지금 보이는 화면(새 메일 또는 폴더 이름)과, 메일함을 새로 열 때 보일 화면. */
  let mailView = $state<string>();
  let mailInitial = $state<string>();
  let adminMailbox = $state<ReturnType<typeof AdminMailbox>>();
  let userMailbox = $state<ReturnType<typeof Mailbox>>();
  const railActions = $derived(roles ? [
    ...(roles.has_mailbox ? [{ id: "rules", icon: "rules" as IconName, text: t("personalSenderRules") }] : []),
    { id: "signOut", icon: "signOut" as IconName, text: t("signOut") },
  ] : []);
  const section = $derived(
    (Object.keys(sectionScreens) as Section[]).find((key) =>
      sectionScreens[key].includes(screen) && !(key === "domains" && screen === "senderRules" && !selected)) ?? null,
  );
  const railCurrent = $derived(
    screen === "mailbox" ? (mailTree.some((m) => m.id === "mailbox:" + mailView) ? "mailbox:" + mailView : "mailbox")
      : screen === "accounts" || screen === "allAccounts" || screen === "account" ? "accounts"
      : screen === "domainDetail" ? "domainOverview"
      : screen === "limits" && (!limitsView || limitsView.domain) ? "limits"
      : screen === "dns" ? "dns"
      : screen === "senderRules" ? (!selected && personalRulesSelected ? "rules" : "spam")
      : section,
  );
  async function openSpam() {
    personalRulesSelected = false;
    if (managesDomains && selected) await loadRules(selected);
    else if (roles?.has_mailbox) await loadRules(null);
    else {
      rulePage = null;
      go("senderRules");
    }
  }
  let contactsPage = $state<Contacts>();
  let contactLists = $state<Record<string, { email: string; name: string; description: string }[]>>({});
  const contactScope = $derived(String(selected?.id ?? "personal"));

  function openSection(id: string) {
    if (id === "overview") go("overview");
    else if (id === "spam") void act(openSpam);
    else if (id === "queue") void act(loadQueue);
    else if (id === "audit") void act(loadAudit);
    else if (id === "contacts") { if (selected) go("contacts"); }
    else if (id === "backups") go(id);
    else if ((id === "users" || id === "storage" || id === "applications" || id === "system") && roles?.server_admin) go(id);
    else void act(() => loadDomains());
  }
  /** 관리자 개인 메일함을 고른 도메인에 만든다. 메일함 화면의 단추로만 부른다(말없이 만들지 않는다). */
  async function createPersonalMailbox() {
    if (!selected) return;
    await api("mail/mailbox", "POST", { domain: selected.id });
    roles = await api("session");
    await openPersonalMailbox(mailView);
  }
  async function openPersonalMailbox(initial?: string) {
    if (domainMail) {
      if (screen === "mailbox") adminMailbox?.open(initial ?? "Inbox");
      else {
        mailDomain = selected ? String(selected.id) : "";
        mailInitial = initial;
        go("mailbox");
      }
      return;
    }
    if (roles?.has_mailbox) {
      if (screen === "mailbox" && initial) userMailbox?.open(initial);
      else { mailInitial = initial; go("mailbox"); }
    } else {
      mailView = initial;
      go("mailbox");
    }
  }
  function openRail(id: string) {
    if (id.startsWith("mailbox:")) {
      if (mailboxNeedsDomain) return;
      const view = id.slice("mailbox:".length);
      void act(() => openPersonalMailbox(view));
      return;
    }
    if (id === "domainOverview") {
      backToDomain();
      return;
    }
    if (id === "limits" && roles?.server_admin) {
      if (selected) openDomain(selected, "limits");
      else { limitsView = null; go("limits"); }
      return;
    }
    if (id === "accounts" || id === "dns") {
      if (selected) openDomain(selected, id);
      return;
    }
    if (id === "mailbox") {
      if (mailboxNeedsDomain) return;
      void act(() => openPersonalMailbox(undefined));
      return;
    }
    else if (id === "rules") { personalRulesSelected = true; void act(() => loadRules(null)); }
    else if (id === "signOut") void act(logout);
    else openSection(id);
  }
  function openDomain(d: Domain, to: DomainTool) {
    selected = d;
    void act(() => to === "accounts" ? loadAccounts(d) : to === "limits" ? loadLimits("domains", d.id, d.name)
      : to === "admins" ? loadAdmins(d) : to === "aliases" ? loadAliases(d) : to === "traffic" ? loadTraffic(d)
      : to === "rules" ? loadRules(d) : loadDns(d));
  }
  const selectedIndex = $derived(selected ? domains.findIndex((d) => d.id === selected!.id) : -1);
  const selectedSummary = $derived(selectedIndex >= 0 ? domains[selectedIndex] : null);
  /** 목록을 다시 읽어 최신 요약으로 도메인 상세를 연다. 목록에 없으면 목록을 보인다. */
  async function openDomainDetail(d: Domain) {
    await loadDomains();
    while (next !== null && !domains.some(item => item.id === d.id)) await loadDomains(true);
    const found = domains.find((item) => item.id === d.id);
    if (found) {
      selected = found;
      screen = "domainDetail";
    }
  }
  const backToDomain = () => { if (selected) void act(() => openDomainDetail(selected!)); };
  const domainTab = $derived(
    screen === "domainDetail" ? "overview"
      : screen === "accounts" || screen === "account" || (screen === "limits" && !limitsView?.domain) ? "accounts"
      : screen === "limits" ? "limits"
      : screen === "administrators" ? "admins"
      : screen === "domainTraffic" ? "traffic"
      : screen === "senderRules" ? "rules"
      : screen === "aliases" || screen === "dns" ? screen
      : null,
  );
  const step = $derived(
    screen === "setup"
      ? 0
      : screen === "domain"
        ? 1
        : screen === "account"
          ? 2
          : -1,
  );
  const setupSteps = $derived(step >= 0 && (!roles || !domains.length));
  // 화면을 바꾸면 본문 스크롤을 맨 위로 돌린다.
  let scroller = $state<HTMLDivElement>();
  $effect(() => {
    void screen;
    scroller?.scrollTo(0, 0);
  });
  const domainHeader = $derived(!!roles && !setupSteps && !!selected && domainTab !== null);
  // 로그인한 뒤의 모든 기능 화면은 같은 너비를 써서 화면을 옮겨도 제목 자리가 움직이지 않는다.
  const wide = $derived(!!roles && !setupSteps);
  // 넓은 배치로 짠 화면만 내용이 그 너비를 다 쓴다. 나머지 화면은 같은 자리에서 좁은 폭으로 놓인다.
  type AccountSetting = "appearance" | "language" | "security";
  let accountDialog = $state<Dialog>();
  let accountSetting = $state<AccountSetting>("appearance");
  function openAccountSetting(value: string) {
    if (value === "appearance" || value === "language" || value === "security") {
      accountSetting = value;
      accountDialog?.open();
    }
  }
  const full = $derived(domainHeader || ["mailbox", "contacts", "overview", "domains", "queue", "audit", "appearance", "language", "security", "serverRules", "senderRules", "users", "storage", "applications", "system"].includes(screen));
</script>

{#snippet passwordRule()}<PasswordRule value={password} text={t("passwordHint")}/>{/snippet}
{#snippet accountControls(setting: AccountSetting)}
  {#if setting === "security" && roles}
    <AccountSecurity mailbox={roles.has_mailbox} {lang} {t} {busy} {act} signedOut={afterPasswordChange} signOut={()=>act(logout)}/>
  {:else}
    {@const appearance = setting === "appearance"}
    {@const options = appearance ? themes.map(value => ({value, name: t("theme_" + value)})) : [{value:"", name:t("automatic")}, ...names]}
    <dl class="preference-settings">
      {#if !appearance}
        <dt>{t("currentLanguage")}</dt>
        <dd>{names.find(option => option.value === lang)?.name ?? lang}</dd>
      {/if}
      <dt><label for={"account-" + setting + "-select"}>{t(appearance ? "changeAppearance" : "changeLanguage")}</label></dt>
      <dd>
        <select id={"account-" + setting + "-select"} value={appearance ? theme : pref ?? ""} disabled={busy}
          onchange={event => {
            const value = event.currentTarget.value;
            if (appearance) theme = selectTheme(value);
            else void act(() => language(value));
          }}>
          {#each options as option}
            <option value={option.value}>{option.name}</option>
          {/each}
        </select>
      </dd>
    </dl>
  {/if}
{/snippet}
{#snippet languageMenu(variant: "field" | "quiet", icon?: IconName, menuAlign: "end" | "start" | "center" = "end", label = t("language"))}
  <Dropdown
    {variant}
    {icon}
    {menuAlign}
    --menu-medium-height="var(--tab-bar-surface-height)"
    options={roles
      ? [{ value: "", name: t("automatic") }, ...names]
      : names}
    selected={roles ? (pref ?? "") : lang}
    {label}
    disabled={busy}
    change={(v) => act(() => language(v))}
  />
{/snippet}
{#snippet domainScope()}
  {#if addsDomains && scopeDomainsLoaded && !scopeDomains.length && !selected}
    <Button variant="secondary" fieldStyle width="fill" icon="plus" disabled={busy || composing} onclick={() => (wizard = true)}>{t("addDomain")}</Button>
  {:else if scopeDomains.length}
    <DomainDropdown
      options={scopeDomains.map((d) => ({ value: String(d.id), name: d.name }))}
      displayValue={selected && String(selected.id) === scopeValue ? selected.name : undefined}
      selected={scopeValue}
      label={t("domainScope")}
      disabled={busy || composing}
      action={addsDomains ? { label: t("addDomain"), icon: "plus", run: () => (wizard = true) } : undefined}
      change={(value) => {
        const found = scopeDomains.find((d) => String(d.id) === value);
        if (screen === "queue" || screen === "contacts") {
          selected = found ?? null;
          if (screen === "contacts" && !selected) go("overview");
          return;
        }
        if (screen === "senderRules" && found) {
          void act(() => loadRules(found));
          return;
        }
        if (screen === "limits" && roles?.server_admin && found) {
          void act(async () => {
            await loadLimits("domains", found.id, found.name);
            selected = found;
          });
          return;
        }
        if (screen === "mailbox" && domainMail) {
          if (found && adminMailbox?.filter(value)) {
            mailDomain = value;
            selected = found;
          }
          return;
        }
        void act(() => found ? openDomainDetail(found) : loadDomains());
      }}
    />
  {/if}
{/snippet}
<div class="shell" class:bare={!roles}>
  {#if roles}
    <SideBar
      brand="Crayon Email"
      leading={navItems.filter((i) => i.id === "overview")}
      items={navItems.filter((i) => i.id !== "overview")}
      actions={railActions}
      current={railCurrent}
      label={t("mainMenu")}
      actionsLabel={t("accountMenu")}
      collapseLabel={t("collapseSidebar")}
      closeLabel={t("closeMenu")}
      disabled={busy || composing}
      bind:open={sidebarOpen}
      scope={managesDomains ? domainScope : undefined}
      select={openRail}
    />
  {/if}
  <div class="panel">
    <div class="scroll" bind:this={scroller}>
      {#if roles}
        {@const accountLabel = t("namedAccount").replace("{name}", () => roles!.login)}
        <div class="account-bar">
        {#if !sidebarOpen}
        <span class="sidebar-launcher"><Button variant="plain" size="small" icon="sidebar"
          label={t("expandSidebar")} expanded={false} onclick={() => (sidebarOpen = true)} /></span>
        {/if}
          <Dropdown variant="quiet" icon="accounts" size="small" menuAlign="end"
            options={["appearance", "language", "security"].map(value => ({value, name:t(value === "security" ? "securityMenu" : value)}))}
            selected="" displayValue={accountLabel} label={accountLabel} disabled={busy || composing}
            change={openAccountSetting}>
            {#snippet optionIcon(option)}
              <DesignIcon name={option.value === "language" ? "domains" : option.value === "appearance" ? "appearance" : "security"}/>
            {/snippet}
          </Dropdown>
        </div>
        <Dialog bind:this={accountDialog} headingIcon={accountSetting === "security" ? "security" : undefined} compact label={t(accountSetting === "security" ? "securityMenu" : accountSetting)} doneLabel={t("closeMenu")}>
          {@render accountControls(accountSetting)}
          {#if error}<p role="alert">{t(error)}</p>{/if}
        </Dialog>
      {/if}
  {#if screen === "setup"}<div class="setup-bar">{@render languageMenu("field", "domains")}</div>{/if}
  {#if roles}
    {#if currentTitle || screen==="domainDetail"}<h1 class="sr-only">{screen==="domainDetail"?selected?.name:currentTitle}</h1>{/if}
  {/if}
  <main class="single" class:domains-page={screen === "domains"} class:auth-page={screen === "login" || screen === "signup" || screen === "invite"}>
    <article aria-busy={busy} class:wide class:full>
      {#snippet addContactButton()}
        <Button variant="secondary" size="small" icon="plus" onclick={() => contactsPage?.openAdd()}>{t("actionAdd")}</Button>
      {/snippet}
      {#if selected && ((domainHeader && screen !== "limits") || screen === "queue" || screen === "mailbox" || screen === "contacts")}<DomainHeader {act} domain={selected} description={(selectedSummary ?? scopeDomains.find(domain => domain.id === selected?.id))?.description}
          action={screen === "contacts" ? addContactButton : undefined}
          createAccount={screen === "accounts" || screen === "account" ? () => go("account") : undefined}
          {t} disabled={busy}/>{/if}
      {#snippet credentialForm()}
      <form
        onsubmit={(e) => {
          e.preventDefault();
          void act(submit);
        }}
      >
        {#if screen === "login" || screen === "setup"}
          {#if screen === "setup" && promptForToken}<div class="setup-token">
            <Field label={t("initialSetupToken")} type="password" autocomplete="off" bind:value={setupToken} disabled={busy} hint={t("setupTokenHint")}/>
          </div>{/if}
          <Field
            label={t("username")}
            bind:value={login}
            autocomplete="username"
            disabled={busy}
            hint={screen === "setup" ? t("setupUsernameHint") : undefined}
          />
          <Password
            label={t("password")}
            show={t("showPassword")}
            hide={t("hidePassword")}
            bind:value={password}
            autocomplete={screen === "setup"
              ? "new-password"
              : "current-password"}
            disabled={busy}
            hint={screen === "setup" ? passwordRule : undefined}
          />
        {:else if screen === "domain"}<DomainNameField label={t("domainName")} bind:value={name} disabled={busy}/>
        {:else}<Field
            label={t("localPart")}
            suffixText={selected ? "@" + selected.name : undefined}
            bind:value={name}
            disabled={busy}
          />
          {#if screen === "account"}<Password
              label={t("password")}
              show={t("showPassword")}
              hide={t("hidePassword")}
              bind:value={newPassword}
              autocomplete="new-password"
              disabled={busy}
            />{/if}
        {/if}
        {#if screen === "login"}
          <Button type="submit" size="large" width="fill" disabled={busy}>{t(busy ? "loading" : "signIn")}</Button>
          <SsoButtons {t} {busy}/>
          {#if signupOpen}
            <p class="signup-prompt">{t("signupPrompt")} <button type="button" disabled={busy} onclick={() => { error = ""; screen = "signup"; }}>{t("signupLink")}</button></p>
          {/if}
        {:else if screen === "setup"}
          {#if error}<p class="error" role="alert">{t(error)}</p>{/if}
          <Button type="submit" size="large" width="fill" disabled={busy}>{t(busy ? "loading" : "createAdmin")}</Button>
          <p class="setup-note">{t("setupNote")}</p>
        {:else}
        <div class="actions" class:account-actions={screen === "account"}>
          <Button type="submit" disabled={busy}>
            {t(
              busy
                ? "loading"
                : screen === "domain"
                  ? "domainStep"
                  : "create",
            )}
          </Button>
          {#if screen === "account" && selected}<Button
              variant="secondary"
              disabled={busy}
              onclick={() => go("accounts")}
            >
              {t("cancelEdit")}
            </Button>
          {:else if screen === "domain"}<Button
              variant="secondary"
              disabled={busy}
              onclick={() => act(() => loadDomains())}
            >
              {t("back")}
            </Button>{/if}
        </div>
        {/if}
      </form>
      {/snippet}
      {#snippet pageContent()}
      {#if screen === "loading"}<!-- 처음 불러오는 동안은 빈 화면이다. -->
      {:else if screen === "failed"}<PageTitle title={t("product")}/>
        <Button disabled={busy} onclick={() => act(initialize)}>
          {t("retry")}
        </Button>
      {:else if screen === "login"}
        <AuthPanel icon="signIn" title={t("signIn")}
          notice={passwordChanged ? t("securityChanged") : undefined} error={error ? t(error) : undefined}>
          {@render credentialForm()}
        </AuthPanel>
      {:else if screen === "invite"}
        <AuthPanel title={t("accountStep")} description={t("inviteAccept")} error={error ? t(error) : undefined}>
          <form onsubmit={event => { event.preventDefault(); void act(acceptInvite); }}>
            <Field label={t("domainName")} value={inviteDomain} readOnly required={false}/>
            <Field label={t("localPart")} bind:value={name} disabled={busy}/>
            <Password label={t("password")} show={t("showPassword")} hide={t("hidePassword")}
              autocomplete="new-password" bind:value={newPassword} disabled={busy}/>
            <Button type="submit" disabled={busy}>{t("create")}</Button>
          </form>
        </AuthPanel>
      {:else if screen === "signup"}
        <AuthPanel icon="accounts" title={t("signupLink")}
          error={error ? t(error) : undefined}>
          <SignUpForm {t} {busy} {act} back={() => { error = ""; screen = "login"; }}
            done={async (name, secret) => { login = name; password = secret; screen = "login"; await submit(); }}/>
        </AuthPanel>
      {:else if screen === "setup"}<div class="setup">
          <header>
            <h1>{t("adminStep")}</h1>
            <p>{t("adminHelp")}</p>
          </header>
          {@render credentialForm()}
        </div>
      {:else if screen === "domain"}
        <PageTitle title={t("domainStep")}/>
        <p>{t("domainHelp")}</p>
        {@render credentialForm()}
      {:else if screen === "domains"}<div class="stack" class:domains-empty={!domains.length}>
          <PageTitle title={t("domains")}/>
          {#if !domains.length && addsDomains}<div class="empty-domain-action"><Button icon="plus" disabled={busy} onclick={() => (wizard = true)}>{t("addDomain")}</Button></div>{/if}
          {#if domains.length}<DomainList {domains} {lang} {t} disabled={busy}
            open={d=>{ selected = d; error = ""; screen = "domainDetail"; }}/>{/if}
          {#if next}<div class="actions">
            <Button
                disabled={busy}
                variant="secondary"
                onclick={() => act(() => loadDomains(true))}
              >
                {t("loadMore")}
              </Button>
          </div>{/if}
        </div>
      {:else if screen==="domainDetail" && selectedSummary}
        <DomainOverview saved={() => openDomainDetail(selectedSummary!)} bind:domain={domains[selectedIndex]} {lang} {t} {busy} {act}
          refresh={async () => {
            await loadDomains();
            if (domains.length === 0) go("overview");
          }}>
          {#key selectedSummary.id}
            {@const domain = selectedSummary}
            {@const base = "domains/"+domain.id}
            {#key recordsRevision}
              <DomainSection id="dns-records" framed={false} load={()=>loadDnsRecords(domain.id)} {t}>
                {#snippet children(data, refresh)}
                  {@const rows = [...data.plan.records, ...wizardPolicyRows(data.plan, data.policies)]}
                  {#if rows.length}
                    <Card title={t("dnsRecordsHeading")} icon="dns" wide>
                      {#snippet actions()}
                        <Button variant="plain" size="small" disabled={busy} onclick={() => act(async () => {
                          await api(base + "/dns/verify", "POST");
                          refresh();
                        })}>{t("refreshDnsRecords")}</Button>
                      {/snippet}
                      <Records include={data.include} {rows} checked={data.checked} {t}/>
                    </Card>
                  {/if}
                  <div class="policy-cards">
                    {#each policyKinds as kind}
                      {@const policy = data.policies[kind]}
                      {@const proposed = policyRecord(data.plan, kind, policy)}
                      <Card title={t(kind + "Title")} icon={kind === "spf" ? "rules" : "security"}>
                        {#snippet actions()}
                          <Button variant="plain" size="small" disabled={busy} onclick={() => act(() => data.recheck(kind))}>{t(kind + "Check")}</Button>
                        {/snippet}
                        <p role="status">{t(kind === "spf" && data.include && policy.state === "published" && !hasServiceInclude(policy.values[0], data.include)
                          ? "dns_includeMissing" : kind + "_" + policy.state)}</p>
                        {#each policy.values as value}<code>{value}</code>{/each}
                        {#if proposed}<code>{proposed.value}</code>{/if}
                      </Card>
                    {/each}
                  </div>
                {/snippet}
              </DomainSection>
            {/key}
            <DomainSection id="traffic" framed={false} load={()=>api<DailyTraffic[]>(base+"/traffic?days=366")} {t}>
              {#snippet children(days)}
                <TrafficPanel periods {days} {lang} {t}/>
              {/snippet}
            </DomainSection>
          {/key}
        </DomainOverview>
      {:else if screen==="domainTraffic" && selected}
        <div class="stack">
          <PageTitle title={selected.name}/>
          <TrafficPanel periods days={trafficDays} {lang} {t}>
            {#snippet actions()}
              <Button variant="plain" disabled={busy} onclick={backToDomain}>{t("back")}</Button>
            {/snippet}
          </TrafficPanel>
          <MonthlyForwarding months={forwardingMonths} {lang} {t}/>
        </div>
      {:else if screen==="limits"}
        <div class="stack">
          {#if !limitsView}<PageTitle icon="limits" title={t("domainLimits")}/>{/if}
          {#if roles?.server_admin && (!limitsView || limitsView.domain)}
            <DomainSearch {t} disabled={busy} selectDomain={d => act(async () => {
              await loadLimits("domains", d.id, d.name);
              selected = d;
            })}/>
          {/if}
          {#if limitsView}
            {#key limitsView.endpoint}<Limits initial={limitsView} bind:usage={limitsView.usage} {lang} {t} {busy} {act} back={()=>limitsView!.domain ? backToDomain() : go(selected ? "accounts" : "allAccounts")}/>{/key}
          {:else if !scopeDomains.length}<p>{t("emptyOwnDomains")}</p>{/if}
        </div>
      {:else if screen === "senderRules" && !rulePage}
        <Card borderless icon="rules" title={t("spamMenu")}><p>{t("selectDomainHint")}</p></Card>
      {:else if (screen==="senderRules" || screen==="serverRules") && rulePage}
        {#key selected?.id ?? screen}<SenderRules server={screen==="serverRules"} domain={selected} initial={rulePage} threshold={ruleThreshold} {t} {act} {busy} back={screen==="serverRules" ? undefined : ()=>selected ? backToDomain() : go("mailbox")}/>{/key}
      {:else if screen==="administrators" && selected && adminPage && roles?.server_admin}
        <Administrators domain={selected} initial={adminPage} {t} {act} {busy} back={backToDomain}/>
      {:else if screen==="aliases" && selected && aliasDirectory}
        <Aliases domain={selected} initial={aliasDirectory} {t} {act} {busy} back={backToDomain}/>
      {:else if (screen==="appearance" || screen==="language") && roles}
        <PageTitle icon="settings" title={t(screen)}/>
        <Card icon="settings" title={t(screen)}>
          {@render accountControls(screen)}
        </Card>
      {:else if screen==="security" && roles}
        <PageTitle icon="security" title={t("securityMenu")}/>
        {@render accountControls("security")}
      {:else if screen==="users" && roles?.server_admin}
        <PageTitle icon="accounts" title={t("users")}/>
        <RegisteredUsers {t}/>
      {:else if screen==="storage" && roles?.server_admin}
        <DatabaseStorage {t}/>
      {:else if screen==="applications" && roles?.server_admin}
        <h2><HeadingLabel icon="applications" text={t("applications")}/></h2>
        <div class="page">
          <ServiceDnsSettings {t} {busy} {act}/>
          <SsoSettings service="Google" {t} {busy} {act}/>
          <SsoSettings service="GitHub" {t} {busy} {act}/>
          <SsoSettings service="SSO" {t} {busy} {act}/>
        </div>
      {:else if screen==="system" && roles?.server_admin}
        <SystemStatus {t} {lang} expired={()=>{roles=null;go("login")}}/>
      {:else if screen==="audit" && roles && auditPage}
        <AuditLog initial={auditPage} domains={scopeDomains} {lang} {t} {act} {busy}/>
      {:else if screen==="mailbox" && domainMail}
        <AdminMailbox readOnly={!roles?.server_admin} bind:this={adminMailbox} {t} {lang} initial={mailInitial} initialDomain={mailDomain} bind:view={mailView}/>
      {:else if screen==="mailbox" && roles?.client_mail_only}
        <PageTitle icon="mailbox" title={t("mailbox")}/>
        <p>{t("clientMailOnly")}</p>
      {:else if screen==="mailbox" && roles?.has_mailbox}
        <Mailbox bind:this={userMailbox} {lang} {t} bind:folderId initial={mailInitial} bind:view={mailView} edit={v=>composing=v} expired={()=>{roles=null;go("login")}} />
      {:else if screen==="mailbox" && roles && !roles.has_mailbox}
        <PageTitle icon="mailbox" title={mailView === "compose" ? t("newMail") : mailView ? t("folder" + mailView) : t("folderInbox")}/>
        <div class="personal-mailbox">
          <p>{t("personalMailboxHelp")}</p>
          {#if (roles.server_admin || roles.domain_admin) && selected}<div><Button disabled={busy} onclick={() => act(createPersonalMailbox)}>{t("personalMailboxCreate").replace("{address}", "admin@" + selected.name)}</Button></div>
          {:else if managesDomains}<p class="hint">{t("personalMailboxPickDomain")}</p>
          {:else}<p>{t("noPersonalMailbox")}</p>{/if}
        </div>
      {:else if screen==="overview" && roles}
        <Overview {t} {lang} expired={()=>{roles=null;go("login")}}/>
      {:else if screen==="contacts" && roles && selected}
        <PageTitle icon="contacts" title={t("contacts")}/>
        {#key selected?.id}<Contacts bind:this={contactsPage} {t} contacts={contactLists[contactScope] ?? []} add={contact => { (contactLists[contactScope] ??= []).push(contact); }}/>{/key}
      {:else if screen==="backups" && roles}
        <PageTitle icon="backups" title={t("backups")}/>
        <MailBackup {t}/>
      {:else if screen==="queue" && roles && queuePage}
        <MailQueue initial={queuePage} {t} {lang} {busy} {act}/>
      {:else if screen==="dns" && selected && dnsPlan}
        <DnsConfiguration serverAdmin={!!roles?.server_admin} {lang} initial={dnsPlan} domainId={selected.id} {t} {act} {busy}/>
      {:else if screen === "allAccounts"}<div class="stack">
          <PageTitle icon="accounts" title={t("accounts")}/>
          <AllAccounts {lang} domains={scopeDomains} {t} {busy} {act}
            create={(d) => act(async () => { await loadAccounts(d); go("account"); })}
            onDisabled={async () => { if (!roles?.server_admin) roles = await api("session"); }}/>
        </div>
      {:else if (screen === "accounts" || screen === "account") && selected}<div class="stack">
          <PageTitle icon="accounts" title={t("accounts")}/>
          {#if !selected.active}<p>{t("domainAccountsDisabled")}</p>{/if}
          <AccountTable {lang} bind:accounts {t} {busy} {act} refresh={()=>loadAccounts(selected!)}
            onDisabled={async () => { if (!roles?.server_admin) roles = await api("session"); }}/>
          {#if next}<div class="actions">
            <Button
              disabled={busy}
              variant="secondary"
              onclick={() => act(() => loadAccounts(selected!, true))}
            >
              {t("loadMore")}
            </Button>
          </div>{/if}
        </div>
      {/if}
      {/snippet}
      {#if domainHeader && domainTab !== "overview" && screen !== "accounts" && screen !== "account"}
        <Card>{@render pageContent()}</Card>
      {:else}
        {@render pageContent()}
      {/if}
      {#if screen === "account" && selected}
        <dialog class="wizard-dialog account-dialog compact-width" aria-labelledby="create-account-title"
          use:openModal oncancel={(event) => { event.preventDefault(); if (!busy) go("accounts"); }}>
          <div class="dialog-body">
            <h2 id="create-account-title">{t("accountStep")}</h2>
            {@render credentialForm()}
            {#if error}<p class="error" role="alert">{t(error)}</p>{/if}
          </div>
        </dialog>
      {/if}
      {#if error && screen !== "account" && screen !== "login" && screen !== "signup" && screen !== "invite" && screen !== "setup"}<p class="error" role="alert">{t(error)}</p>{/if}
    </article>
  </main>
      {#if !roles && screen !== "setup"}<div class="toolbar">{@render languageMenu("quiet", undefined, "center")}</div>{/if}
    </div>
  </div>
</div>

{#if wizard && addsDomains}
  <DomainWizard {t} close={domain => {
      wizard = false;
      if (!domain) return;
      selected = domain;
      recordsRevision++;
      if (screen === "mailbox" && domainMail) mailDomain = String(domain.id);
      void act(async () => {
        const keepOverview = screen === "overview";
        roles = await api("session");
        await openDomainDetail(domain);
        if (keepOverview) screen = "overview";
      });
    }}/>
{/if}

<style>
  .preference-settings {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr);
    align-items: baseline;
    gap: var(--space-md);
    margin: 0;
  }
  .preference-settings dd { margin: 0; }
  .preference-settings select {
    width: 100%;
    min-width: 0;
    height: var(--button-medium-height);
    padding-inline: var(--space-sm);
    border: var(--input-border-width) solid var(--input-border);
    border-radius: var(--input-radius);
    background-color: var(--input-background);
    color: var(--color-text);
    font: inherit;
  }
  .policy-cards {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 20rem), 1fr));
    gap: var(--space-md);
    margin-block-start: var(--space-md);
  }
  .policy-cards code { overflow-wrap: anywhere; }

  .signup-prompt { margin: 0; text-align: center; color: var(--color-text-secondary); }
  .signup-prompt button { padding: 0; border: 0; background: transparent; color: var(--color-text); font: inherit; text-decoration: underline; cursor: pointer; }
  .signup-prompt button:disabled { opacity: var(--state-disabled); cursor: default; }
  .account-dialog > .dialog-body { min-height: 0; }
  .account-actions { justify-content: flex-end; }
  .account-dialog h2 { margin: 0; font-size: var(--text-title-size); }
</style>
