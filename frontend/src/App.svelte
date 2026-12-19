<script lang="ts">
  import { MediaQuery } from "svelte/reactivity";
  import DesignMessageHost from "./design/DesignMessageHost.svelte";
  import DesignMessage from "./design/DesignMessage.svelte";
  import { notify } from "./design/messages";
  import DomainConnections from "./domains/DomainConnections.svelte";
  import Subscription from "./pages/Subscription.svelte";
  import { isCloudSite } from "./services/cloudAuth";
  import GatewaySettings from "./pages/GatewaySettings.svelte";
  import PolarSettings from "./pages/PolarSettings.svelte";
  import BillingReturn from "./pages/BillingReturn.svelte";
  import Landing from "./pages/Landing.svelte";
  import LegalPage from "./pages/LegalPage.svelte";
  import { legalDocFromPath, type LegalDocId } from "./pages/legal";
  import AccountWithdrawal from "./auth/AccountWithdrawal.svelte";
  import RegisteredUsers from "./pages/RegisteredUsers.svelte";
  import ServiceDnsSettings from "./pages/ServiceDnsSettings.svelte";
  import DatabaseStorage from "./pages/DatabaseStorage.svelte";
  import MailBackup from "./pages/MailBackup.svelte";
  import { contactBook, contactScopeKey, type Contact } from "./pages/contactBook";
  import Contacts from "./pages/Contacts.svelte";
  import HeadingLabel from "./design/Widgets/HeadingLabel.svelte";
  import PageTitle from "./design/Widgets/PageTitle.svelte";
  import DnsConfiguration from "./domains/DnsConfiguration.svelte";
  import { type Plan as DnsPlan } from "./domains/setupGuide";
  import MailQueue, { readQueue, type QueuePage } from "./pages/MailQueue.svelte";
  import type {DailyTraffic} from "./design/Widgets/TrafficTable.svelte";
  import MonthlyForwarding, {type MonthlyUsage} from "./domains/MonthlyForwarding.svelte";
  import Card from "./design/DesignCard.svelte";
  import TrafficPanel from "./design/Widgets/TrafficPanel.svelte";
  import {setPageTitle} from "./design/Widgets/pageTitle";
  import PasswordRule from "./design/Widgets/PasswordRule.svelte";
  import SignUpForm from "./auth/SignUpForm.svelte";
  import SidebarGroupHeading from "./design/Widgets/SidebarGroupHeading.svelte";
  import SsoSettings from "./pages/SsoSettings.svelte";
  import { restoreCloud, usingCloud, clearCloud, cloudEnabled, googleAvailable, linkGoogle } from "./services/cloudAuth";
  import SsoButtons from "./auth/SsoButtons.svelte";
  import NavList from "./design/DesignNavList.svelte";
  import SidebarBookmark from "./design/Widgets/SidebarBookmark.svelte";
  import SideBar from "./design/Widgets/SideBar.svelte";
  import CrayonMark from "./design/Widgets/CrayonMark.svelte";
  import DomainDropdown from "./domains/DomainDropdown.svelte";
  import AuthPanel from "./design/Widgets/AuthPanel.svelte";
  import Icon, { type IconName } from "./design/DesignIcon.svelte";
  import AuditLog, {readAudit,type AuditPage} from "./pages/AuditLog.svelte";
  import Overview from "./pages/Overview.svelte";
  import DomainForwarding from "./pages/DomainForwarding.svelte";
  import ForwardPage from "./pages/ForwardPage.svelte";
  import SystemStatus from "./pages/SystemStatus.svelte";

  import SenderRules, {readRules, thresholdPath, type RulePage} from "./domains/SenderRules.svelte";
  import Administrators, {readAdmins, type AdminPage} from "./domains/Administrators.svelte";
  import Aliases from "./domains/Aliases.svelte";
  import { readAliasDirectory, readAccounts, type Account, type Domain, type DomainSummary, type Page } from "./services/domain-directory";
  import DomainList from "./domains/DomainList.svelte";
  import DomainSection from "./domains/DomainSection.svelte";
  import { validDomainName } from "./domains/domainName";
  import DomainNameField from "./domains/DomainNameField.svelte";
  import DomainWizard from "./domains/DomainWizard.svelte";
  import ReceiveBanner from "./domains/ReceiveBanner.svelte";
  import DomainOverview from "./domains/DomainOverview.svelte";
  import DomainSearch from "./domains/DomainSearch.svelte";
  import DomainHeader from "./domains/DomainHeader.svelte";
  import type { DomainTool } from "./domains/domain-tools";
  import AllAccounts from "./domains/AllAccounts.svelte";
  import AccountTable from "./domains/AccountTable.svelte";
  import MailLabels from "./mailbox/MailLabels.svelte";
  import Dialog from "./design/DesignDialog.svelte";
  import AccountPassword from "./pages/AccountPassword.svelte";
  import AccountSecurity from "./pages/AccountSecurity.svelte";
  import Limits, {type LimitsView,type Usage} from "./pages/Limits.svelte";
  import EmptyMailbox from "./mailbox/EmptyMailbox.svelte";
  import AdminMailbox, { adminFolders } from "./mailbox/AdminMailbox.svelte";
  import Mailbox from "./mailbox/Mailbox.svelte";
  import { onMount, setContext, tick } from "svelte";
  import Button from "./design/DesignButton.svelte";
  import Field from "./design/DesignTextField.svelte";
  import Password from "./design/DesignPasswordField.svelte";
  import Dropdown from "./design/DesignDropdownButton.svelte";
  import { api, ApiError } from "./services/api";
  import { chooseLocale, translate } from "./services/language";
  import { loadTheme, pinTheme, selectTheme, themes } from "./services/theme";
  let theme = $state(loadTheme());
  let composing=$state(false);
  let sidebarOpen = $state(true);
  /** 사이드바 도메인 선택에 보이는 도메인(첫 페이지). */
  const mobileHeader = new MediaQuery("(max-width: 600px)");
  let scopeDomainsLoaded = $state(false);
  let scopeDomains = $state<DomainSummary[]>([]);
  let passwordChanged=$state(false);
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
  const names = [
    { value: "ko", name: "한국어" },
    { value: "en", name: "English" },
    { value: "ja", name: "日本語" },
    { value: "zh-CN", name: "简体中文" },
    { value: "zh-TW", name: "繁體中文" },
  ];
  const tags = names.map(({ value }) => value);
  type Screen =
    | "backups"
    | "connections"
    | "domainDetail"
    | "loading"
    | "setup"
    | "login"
    | "landing"
    | "legal"
    | "billingReturn"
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
    | "forward"
    | "preferences"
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
  let accountEmail = $derived(roles?.login ?? "");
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
  // 랜딩과 정책 문서는 늘 밝은 화면으로 보여 준다.
  $effect(() => {
    const lightPage = ["landing", "legal", "login", "signup", "billingReturn"].includes(screen);
    pinTheme(lightPage ? "light" : null);
  });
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
  let dnsSetupDomain = $state<number | null>(null);
  let wizard = $state(false);
  /** 도메인을 관리하는 계정(서버 관리자, 도메인 관리자, 가입한 개인 계정). 도메인이 없으면 메일 계정·메일함을 열 곳이 없다. */
  const managesDomains = $derived(!!roles && (roles.server_admin || roles.domain_admin || roles.tenant));
  /** 도메인을 새로 추가할 수 있는 계정: 서버 관리자와 가입한 개인 계정. */
  const addsDomains = $derived(!!roles && (roles.server_admin || roles.tenant));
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
    if (target === "mailbox" && domainMail && !page.domainId) {
      selected = null;
      await openPersonalMailbox();
      return true;
    }
    if (target === "mailbox" && roles.has_mailbox && !domainMail) { folderId = page.folderId; go(target); return true; }
    if ((target === "accounts" || target === "account") && managesDomains && selected && selected.id === page.domainId) {
      await loadAccounts(selected);
      return true;
    }
    if (target === "allAccounts" && managesDomains) { selected = null; mailDomain = ""; go(target); return true; }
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
      go("contacts");
      return true;
    }
    if (target === "forward" && (roles.tenant || roles.has_mailbox)) { go("forward"); return true; }
    if (target === "connections" && roles.tenant) { go("connections"); return true; }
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
    scopeDomainsLoaded = false;
    scopeDomains = [];
    mailDomain = "";
    activeLabel = "";
    mailInitial = undefined;
    mailView = undefined;
    folderId = undefined;
    roles = await api("session");
    const { locale } = await api<{ locale: string | null }>("preferences/language");
    pref = locale && tags.includes(locale) ? locale : null;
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
    if (forwardCode && roles?.has_mailbox) screen = "forward";
    else if ((roles?.server_admin || (roles?.tenant && !roles.has_mailbox)) && selected) { mailDomain = String(selected.id); screen = "mailbox"; }
    else if (scopeDomainsLoaded && !scopeDomains.length) screen = "mailbox";
    else if (roles?.server_admin) screen = "overview";
    else if (roles?.has_mailbox) screen = "mailbox";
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
  let localAdminRequired = $state(false);
  let setupRequired = $state(false);
  /** 전달 확인 링크의 코드. 로그인 전이면 로그인한 뒤 전달 화면에서 쓴다. */
  let forwardCode = $state("");
  let legalDoc = $state<LegalDocId>("privacy");
  let billingReturnMode = $state<"return" | "success">("return");
  async function initialize() {
    screen = "loading";
    // SSO가 실패하면 서버가 /?sso_error=코드 로 돌려보낸다. 알림으로 보이고 주소에서는 지운다.
    const ssoError = new URLSearchParams(location.search).get("sso_error");
    const signedIn = new URLSearchParams(location.search).get("signed_in") === "1";
    // Domain Connect 승인 뒤 /?connected=도메인ID 로 돌아오면 그 도메인의 연결 창을 열어 레코드를 다시 확인한다.
    const connected = Number(new URLSearchParams(location.search).get("connected")) || 0;
    // 전달 확인 메일의 링크(/?forward-code=코드)로 들어오면 로그인 뒤 전달 화면에서 확인한다.
    const forwardLink = new URLSearchParams(location.search).get("forward-code") ?? "";
    if (/^[0-9a-f]{64}$/i.test(forwardLink)) forwardCode = forwardLink;
    if (ssoError || signedIn || connected || forwardLink) history.replaceState(null, "", location.pathname);
    const setup = await api<{
      setup_required: boolean;
      cloud_auth?: boolean;
      local_admin_required?: boolean;
      default_locale: string;
    }>("setup");
    try {
      await restoreCloud(!!setup.cloud_auth);
    } catch {
      if (signedIn) { screen = "login"; error = "sso_unreachable"; return; }
    }
    serverLang = setup.default_locale;
    lang = chooseLocale(tags, null, navigator.languages, serverLang);
    setupRequired = setup.setup_required;
    localAdminRequired = !!setup.local_admin_required;
    // /return · /success 는 Polar 결제·구독 관리에서 돌아온 복귀 화면이다.
    const cleanPath = location.pathname.replace(/\/+$/, "") || "/";
    if (cleanPath === "/return" || cleanPath === "/success") {
      billingReturnMode = cleanPath === "/success" ? "success" : "return";
      screen = "billingReturn";
      return;
    }
    // /privacy, /terms, /security 는 로그인과 관계없이 정책 문서를 보여 준다.
    const doc = legalDocFromPath(location.pathname);
    if (doc) {
      legalDoc = doc;
      screen = "legal";
      return;
    }
    inviteToken = new URLSearchParams(location.hash.slice(1)).get("invite") ?? "";
    if (inviteToken) {
      const result = await api<{domain: string}>("mailbox-invites/domain", "POST", { token: inviteToken });
      inviteDomain = result.domain;
      screen = "invite";
      return;
    }
    const savedPage: PageLocation | null = history.state?.mailPage;
    if ((usingCloud() || savedPage || signedIn || connected || forwardCode) && !ssoError && !setupRequired) {
      try {
        if (connected) dnsSetupDomain = connected;
        await enter(connected ? { screen: "domainDetail", domainId: connected } : savedPage ?? undefined);
        if (forwardCode && roles?.has_mailbox) go("forward");
        return;
      } catch (e) {
        if (!(e instanceof ApiError && e.status === 401)) {
          // 다른 계정의 도메인이거나 지워진 도메인이면 연결 창 없이 평소처럼 들어간다.
          if (!connected) throw e;
          dnsSetupDomain = null;
          await enter(savedPage ?? undefined);
          return;
        }
        roles = null;
        dnsSetupDomain = null;
      }
    }
    screen = ssoError || signedIn || savedPage ? "login" : "landing";
    if (ssoError) error = ssoError in resources.en ? ssoError : "sso_failed";
  }
  function openLandingAction(destination: "login" | "signup") {
    screen = setupRequired ? "setup" : destination;
  }
  onMount(() => {
    function browserLanguageChanged() {
      if (roles ? pref !== null : chosenBeforeLogin) return;
      lang = chooseLocale(tags, null, navigator.languages, serverLang);
    }
    window.addEventListener("languagechange", browserLanguageChanged);
    void act(initialize);
    return () => {
      window.removeEventListener("languagechange", browserLanguageChanged);
    };
  });
  async function submit() {
    if (screen === "setup" || screen === "login") {
      const chosen = lang;
      if (screen === "setup") {
        try {
          await api("setup", "POST", { login, password, locale: chosen });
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
      if (addsDomains && scopeDomainsLoaded && !scopeDomains.length && roles?.login.includes("@")) {
        wizard = true;
      }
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
    clearCloud();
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
  /** 서버 관리자와 자기 메일함이 없는 도메인 소유자는 도메인 전체 보관함을, 메일함이 있으면 자기 메일함을 연다. */
  const domainMail = $derived(!!(roles?.server_admin || (roles?.tenant && !roles?.has_mailbox)));
  const scopeValue = $derived(screen === "mailbox" && domainMail ? mailDomain : selected ? String(selected.id) : "");
  const needsDomain = $derived(managesDomains && !scopeValue);
  const emptyMailbox = $derived(!!roles && !roles.has_mailbox && (!domainMail || !scopeDomains.length));
  const mailboxNeedsDomain = $derived(needsDomain && (domainMail ? scopeDomains.length === 0 : !roles?.has_mailbox));
  const contactScope = $derived(roles ? JSON.stringify([roles.login, selected?.id ?? null]) : "");
  setContext(contactScopeKey, () => contactScope);
  let contactRows = $state<Contact[]>([]);
  let contactLoadFailed = $state(false);
  let activeGroup = $state("");
  const contactTree = $derived(contactRows.filter(row => row.kind === "group").map(row => ({
    id: "contacts:" + row.groupId, icon: row.icon ?? "accounts" as IconName, text: row.name,
    rename: async () => {
      openRail("contacts:" + row.groupId);
      await tick();
      contactsPage?.openEdit(row);
    },
  })));
  $effect(() => {
    const scope = contactScope;
    let current = true;
    activeGroup = "";
    contactRows = [];
    contactLoadFailed = false;
    if (scope) contactBook(scope).then(rows => {
      if (current) contactRows = rows;
    }).catch(() => { if (current) contactLoadFailed = true; });
    return () => { current = false; };
  });
  /** 가입한 고객: 메일 쓰는 데 필요한 것만 위에 두고, 나머지 관리 화면은 '더 보기' 아래로 모은다. */
  // 가입한 고객(tenant)은 자기 도메인의 관리자이기도 하다. 관리자가 권한만 준 도메인 관리자는 tenant가 아니다.
  const customer = $derived(!!roles?.tenant && !roles.server_admin);
  const moreIds = ["mailbox", "contacts", "spam", "queue", "audit"] as const;
  const navItems = $derived(
    ((roles?.server_admin ? ["overview", "accounts", "dns", "mailbox", "contacts", "spam", "queue", "audit", "users", "storage", "applications", "system"]
      : customer ? ["overview", "forward", "connect", "accounts", "more"]
      : roles?.tenant || roles?.domain_admin ? ["overview", "domainOverview", "accounts", "mailbox", "contacts", "spam", "queue", "audit"]
      : roles ? ["overview", "mailbox", "contacts", "spam", "queue", "audit"] : []) as (Section | "domainOverview" | "accounts" | "dns" | "limits" | "mailbox" | "connect" | "more" | "forward")[])
      .map((id) => ({
        id,
        dividerAfter: id === "audit" && !!roles?.server_admin,
        icon: id === "users" ? "accounts" as const : id === "storage" ? "limits" as const : id === "domainOverview" ? "overview" as const : id === "spam" ? "rules" as const : id === "system" ? "monitor" as const
          : id === "connect" ? "dns" as const : id === "more" ? "more" as const : id === "forward" ? "send" as const : id as IconName,
        text: t(
          id === "overview" ? "dashboardMenu"
            : id === "storage" ? "storageMenu"
            : id === "accounts" ? (customer ? "mailAddresses" : "accounts")
            : id === "connect" ? "connectDomain"
            : id === "forward" ? "forwardMenu"
            : id === "more" ? "moreMenu"
            : id === "mailbox" ? "mailbox"
            : id === "spam" ? "spamMenu"
            : id === "queue" ? "mailQueue"
            : id === "audit" ? "auditLogMenu"
            : id === "system" ? "overviewSystem"
            : id,
        ),
        disabledHint: needsDomain && id !== "accounts" && id !== "contacts" && id !== "connect" ? t("selectDomainHint") : undefined,
        disabled: id === "mailbox" ? mailboxNeedsDomain : needsDomain && (id === "domainOverview" || id === "dns"),
        children: id === "more" ? moreItems : id === "mailbox" && (domainMail || !roles?.client_mail_only) && !mailboxNeedsDomain && (domainMail || roles?.has_mailbox) ? mailTree : id === "contacts" && contactTree.length ? [{ id: "contacts:", icon: "contacts" as IconName, text: t("allContacts") }, ...contactTree] : undefined,
      })),
  );
  const moreItems = $derived(moreIds.map((id) => ({
    id,
    icon: (id === "spam" ? "rules" : id) as IconName,
    text: t(id === "spam" ? "spamMenu" : id === "queue" ? "mailQueue" : id === "audit" ? "auditLogMenu" : id === "mailbox" ? "webMailbox" : id),
    disabled: id === "mailbox" && mailboxNeedsDomain,
    disabledHint: id === "mailbox" && mailboxNeedsDomain ? t("selectDomainHint") : undefined,
  })));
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
  let activeLabel = $state("");
  let mailInitial = $state<string>();
  let adminMailbox = $state<ReturnType<typeof AdminMailbox>>();
  let userMailbox = $state<ReturnType<typeof Mailbox>>();
  let topQuery = $state("");
  const railActions = $derived(roles ? [
    { id: "signOut", icon: "signOut" as IconName, text: t("signOut") },
  ] : []);
  const section = $derived(
    (Object.keys(sectionScreens) as Section[]).find((key) =>
      sectionScreens[key].includes(screen) && !(key === "domains" && screen === "senderRules" && !selected)) ?? null,
  );
  const railCurrent = $derived(
    screen === "forward" ? "forward"
      : emptyMailbox && screen === "mailbox" ? "mailbox:" + (mailView ?? "Inbox")
      : customer && screen === "mailbox" ? "mailbox"
      : customer && (screen === "domainDetail" || screen === "connections") ? "connect"
      : screen === "contacts" ? "contacts:" + activeGroup : screen === "mailbox" ? (mailTree.some((m) => m.id === "mailbox:" + mailView) ? "mailbox:" + mailView : "mailbox")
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

  function openSection(id: string) {
    if (id === "overview") go("overview");
    else if (id === "spam") void act(openSpam);
    else if (id === "queue") void act(loadQueue);
    else if (id === "audit") void act(loadAudit);
    else if (id === "contacts") { go("contacts"); }
    else if (id === "backups") go(id);
    else if ((id === "users" || id === "storage" || id === "applications" || id === "system") && roles?.server_admin) go(id);
    else void act(() => loadDomains());
  }
  async function openPersonalMailbox(initial?: string) {
    if (emptyMailbox) {
      mailView = initial ?? "Inbox";
      go("mailbox");
      return;
    }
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
    if (id === "contacts" || id.startsWith("contacts:")) {
      activeGroup = id.slice("contacts:".length); go("contacts");
      return;
    }
    if (id.startsWith("mailbox:")) {
      const view = id.slice("mailbox:".length);
      void act(() => openPersonalMailbox(view));
      return;
    }
    if (id === "domainOverview") {
      backToDomain();
      return;
    }
    if (id === "more") return;
    if (id === "forward") { if (customer || roles?.has_mailbox) go("forward"); return; }
    if (id === "connect") {
      go("connections");
      return;
    }
    if (id === "limits" && roles?.server_admin) {
      if (selected) openDomain(selected, "limits");
      else { limitsView = null; go("limits"); }
      return;
    }
    if (id === "accounts" || id === "dns") {
      if (selected) openDomain(selected, id);
      else if (id === "accounts") go("allAccounts");
      return;
    }
    if (id === "mailbox") {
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
  type AccountSetting = "security" | "accountSecurityMenu" | "subscription";
  const accountItems: {value: AccountSetting; icon: IconName; key: string}[] = [
    {value: "accountSecurityMenu", icon: "accounts", key: "accountSecurityMenu"},
    {value: "security", icon: "security", key: "securityMenu"},
    {value: "subscription", icon: "limits", key: "subscriptionMenu"},
  ];
  const accountOptions = $derived(accountItems
    .filter(item => item.value !== "subscription" || (roles && !roles.server_admin))
    .map(item => ({...item, name: t(item.key)})));
  let accountSetting = $state<AccountSetting>("accountSecurityMenu");
  const settingsMode = $derived(!!roles && !setupSteps && !["mailbox", "contacts", "loading", "failed", "landing", "legal", "billingReturn", "login", "signup", "invite", "setup"].includes(screen));
  /** 편지함 목록 다음에 주소록을 표시한다. */
  const sidebarItems = $derived.by(() => {
    if (!roles) return [];
    const entry = navItems.find((item) => item.id === "mailbox");
    const folders = entry?.children ?? (roles?.client_mail_only ? [{ id: "mailbox", icon: "mailbox" as IconName, text: t("mailbox") }] : mailTree);
    return emptyMailbox ? folders.map(item => ({...item, disabled: item.id === "mailbox:compose"})) : folders;
  });
  /** 관리 메뉴. '더 보기' 묶음은 펼쳐서 한 줄씩 두고, 메일함은 본 화면에 있으므로 뺀다. */
  const settingsLinks = $derived(navItems
    .flatMap((item) => item.id === "more" ? (item.children ?? []) : [item])
    .filter((item) => item.id !== "mailbox" && item.id !== "spam")
    .map((item) => item.id === "contacts" ? item : { ...item, children: undefined }));
  function isPersonalLink(item: {id: string}) {
    return item.id === "accounts";
  }
  const personalSettings = $derived([
    ...(roles?.has_mailbox && !customer ? [{ id: "forward", icon: "send" as IconName, text: t("forwardMenu") }] : []),
    ...accountOptions.map((item) => ({ id: "pref:" + item.value, icon: item.icon, text: item.name })),
    ...settingsLinks.filter(isPersonalLink),
    ...railActions,
  ]);
  const manageSettings = $derived(settingsLinks.filter(item => item.id !== "contacts" && !isPersonalLink(item)));
  const settingsCurrent = $derived(screen === "preferences" ? "pref:" + accountSetting : railCurrent);
  let settingsNavOpen = $state(false);
  const settingsTitle = $derived([...personalSettings, ...manageSettings].find(item => item.id === settingsCurrent)?.text ?? t("settingsMenu"));
  let settingsDialog = $state<Dialog>();
  $effect(() => { if (settingsMode) settingsDialog?.open(); });
  function selectSetting(id: string) {
    settingsNavOpen = false;
    if (id.startsWith("pref:")) openAccountSetting(id.slice("pref:".length));
    else openRail(id);
  }
  function openSettings() {
    if (managesDomains) go("overview");
    else openAccountSetting("accountSecurityMenu");
  }
  /** 설정 창을 닫으면 메일함 또는 메일함의 빈 화면으로 돌아간다. */
  function dismissSettings() {
    settingsNavOpen = false;
    if (!settingsMode) return;
    void openPersonalMailbox();
  }
  function selectSidebar(id: string) {
    if (id === "settings") openSettings();
    else openRail(id);
  }
  function openAccountSetting(value: string) {
    const item = accountItems.find(item => item.value === value);
    if (item) {
      error = "";
      accountSetting = item.value;
      go("preferences");
    }
  }
  const full = $derived(screen === "preferences" || screen === "allAccounts" || domainHeader || ["mailbox", "contacts", "connections", "overview", "domains", "queue", "audit", "appearance", "language", "security", "serverRules", "senderRules", "users", "storage", "applications", "system"].includes(screen));
</script>

<DesignMessageHost {t}/>

{#snippet passwordRule()}<PasswordRule value={password} text={t("passwordHint")}/>{/snippet}
{#snippet accountPreference(setting: "language" | "appearance")}
  {@const label = t(setting === "appearance" ? "changeAppearance" : "changeLanguage")}
  <Card borderless icon={setting === "appearance" ? "appearance" : "domains"} title={t(setting)}>
    {#if setting === "appearance"}
      {@render themeMenu("field", label)}
    {:else}
      {@render languageMenu("field", undefined, "end", label)}
    {/if}
  </Card>
{/snippet}
{#snippet accountControls(setting: AccountSetting)}
  {#if setting === "accountSecurityMenu" && roles}
    <Card borderless icon="mailbox" title={t("currentEmail")}>
      {#if roles.server_admin}
        <form onsubmit={event => {
          event.preventDefault();
          void act(async () => {
            const saved = await api<string>("account/email", "PUT", {email: accountEmail.trim()});
            if (roles) roles = {...roles, login: saved};
          });
        }}>
          <Field hideLabel label={t("currentEmail")} bind:value={accountEmail} type="email" disabled={busy}>
            {#snippet suffix()}<Button type="submit" variant="plain" icon="check" label={t("save")} disabled={busy || !accountEmail.trim() || accountEmail.trim() === roles?.login}/>{/snippet}
          </Field>
        </form>
      {:else}
        <Field hideLabel label={t("currentEmail")} value={roles.login} type="email" readOnly required={false}/>
        {#if roles.tenant && cloudEnabled() && !usingCloud()}
          {#await googleAvailable() then available}
            {#if available}
              <Button icon="google" disabled={busy} onclick={() => act(async () => {
                const ticket = await api<{user_id:string; ticket:string}>("account/cloud-link", "POST", {});
                await linkGoogle(ticket);
              })}>{t("cloudLinkGoogle")}</Button>
            {/if}
          {/await}
        {/if}
      {/if}
    </Card>
    {@render accountPreference("language")}
    {@render accountPreference("appearance")}
    <AccountPassword {t} {busy} {act} signedOut={afterPasswordChange}/>
    {#if roles && !roles.server_admin}
      <Card borderless icon="trash" title={t("withdrawAccount")}>
        <AccountWithdrawal {t} {busy} {act} {signedOut}/>
      </Card>
    {/if}
  {:else if setting === "subscription" && roles && !roles.server_admin}
    <Subscription {t} {lang}/>
  {:else if setting === "security" && roles}
    <AccountSecurity mailbox={roles.has_mailbox} {lang} {t} {busy} {act} signOut={()=>act(logout)}/>
  {/if}
{/snippet}
{#snippet themeMenu(variant: "field" | "quiet", label = t("appearance"))}
  {@const icons = { light: "sun", dark: "moon", system: "monitor" } as const}
  {#snippet themeIcon()}<Icon name={icons[theme]}/>{/snippet}
  <Dropdown {variant} {label} selected={theme} disabled={busy}
    triggerContent={variant === "quiet" ? themeIcon : undefined}
    options={themes.map(value => ({value, name: t("theme_" + value), icon: icons[value]}))}
    change={value => { theme = selectTheme(value); }}/>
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
{#snippet domainScope(variant: "quiet" | "field" = "quiet", menuAlign: "center" | "end" = "end")}
  {#if addsDomains && scopeDomainsLoaded && !scopeDomains.length && !selected}
    <Button variant="plain" fieldStyle width="fill" icon="plus" disabled={busy || composing} onclick={() => (wizard = true)}>{t("addDomain")}</Button>
  {:else if scopeDomains.length}
    <DomainDropdown
      {variant} {menuAlign}
      options={[{ value: "", name: t("allDomains"), dividerAfter: true }, ...scopeDomains.map(d => ({ value: String(d.id), name: d.name }))]}
      displayValue={selected && String(selected.id) === scopeValue ? selected.name : undefined}
      selected={scopeValue}
      label={t("domainScope")}
      disabled={busy || composing}
      action={addsDomains ? { label: t("addDomain"), icon: "plus", run: () => (wizard = true) } : undefined}
      change={(value) => {
        if (value === "") {
          if (screen === "mailbox" && domainMail && !adminMailbox?.filter("")) return;
          selected = null;
          mailDomain = "";
          if (screen === "accounts" || screen === "account" || screen === "allAccounts") go("allAccounts");
          else if (sectionScreens.domains.includes(screen)) go("overview");
          return;
        }
        const found = scopeDomains.find((d) => String(d.id) === value);
        if (found && (screen === "accounts" || screen === "account" || screen === "allAccounts")) {
          void act(() => loadAccounts(found));
          return;
        }
        if (screen === "queue" || screen === "contacts" || screen === "connections" || screen === "forward") {
          selected = found ?? null;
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
        if (!found) return;
        if (screen === "domainDetail") void act(() => openDomainDetail(found));
        else if (screen === "dns") void act(() => loadDns(found));
        else if (screen === "aliases") void act(() => loadAliases(found));
        else if (screen === "domainTraffic") void act(() => loadTraffic(found));
        else if (screen === "administrators") void act(() => loadAdmins(found));
        else selected = found;
      }}
    />
  {/if}
{/snippet}
<div class="shell" class:bare={!roles} class:framed={!!roles}>
  {#if roles}
    <header class="app-header">
      <div class="app-brand">
        {#if mobileHeader.current}
          <div class="sidebar-toggle">
            <SidebarBookmark expanded={sidebarOpen}
              label={t(sidebarOpen ? "collapseSidebar" : "expandSidebar")} onclick={() => sidebarOpen = !sidebarOpen}/>
          </div>
        {/if}
        <CrayonMark name={t("product")}/>
      </div>
      {#if mobileHeader.current && managesDomains}
        <div class="header-domain">{@render domainScope("quiet", "center")}</div>
      {/if}
      {#if roles.server_admin && screen === "mailbox" && roles.has_mailbox && !domainMail}
        <form class="top-search" role="search" onsubmit={(event) => { event.preventDefault(); void userMailbox?.search(topQuery); }}>
          <Field label={t("searchMail")} hideLabel placeholder={t("searchMail")} leadingIcon="search" type="search"
            bind:value={topQuery} required={false} disabled={busy || composing}/>
        </form>
      {/if}
      <div class="app-tools">
        <Button variant="plain" icon="settings" label={t("settingsMenu")}
          disabled={busy || composing} onclick={() => openAccountSetting("accountSecurityMenu")}/>
      </div>
    </header>
    <SideBar
      brand={mobileHeader.current ? t("product") : undefined}
      scope={managesDomains && !mobileHeader.current ? domainScope : undefined}
      itemsHeading={t("mailFoldersHeading")}
      items={roles.client_mail_only ? sidebarItems.filter(item => item.id !== "mailbox:compose") : sidebarItems}
      actions={[]}
      current={settingsMode ? null : railCurrent}
      label={t("mainMenu")}
      actionsLabel={t("accountMenu")}
      collapseLabel={t("collapseSidebar")}
      closeLabel={t("closeMenu")}
      disabled={busy || composing}
      bind:open={sidebarOpen}
      select={selectSidebar}
    >
      {#snippet afterItems(choose)}
        {#if settingsLinks.some(item => item.id === "contacts")}
          <section class="contact-sidebar" aria-label={t("contacts")}>
            <SidebarGroupHeading title={t("contacts")} addLabel={t("addContactGroup")}
              disabled={busy || composing} add={async () => {
                choose("contacts:");
                await tick();
                contactsPage?.openAdd("group");
              }}/>
            <NavList dense items={[{ id: "contacts:", icon: "contacts", text: t("allContacts") }, ...contactTree]}
              current={screen === "contacts" ? railCurrent : null} label={t("contacts")}
              disabled={busy || composing} select={choose}/>
          </section>
        {/if}
        {#if roles && sidebarItems.some(item => item.id === "mailbox:Trash")}
          {#key roles.login}<MailLabels login={roles.login} {t} selected={activeLabel} disabled={busy || composing || mailView === "compose"} choose={name => {
            mailInitial = screen === "mailbox" && mailView && mailView !== "Outbox" ? mailView : "Inbox";
            activeLabel = activeLabel === name ? "" : name;
            if (screen !== "mailbox") void openPersonalMailbox(mailInitial);
          }}/>{/key}
        {/if}
      {/snippet}
    </SideBar>
  {/if}
  <div class="panel">
    <div class="scroll" bind:this={scroller}>
  {#if screen === "setup"}<div class="setup-bar">{@render languageMenu("field", "domains")}</div>{/if}
  {#if roles}
    {#if currentTitle || screen==="domainDetail"}<h1 class="sr-only">{screen==="domainDetail"?selected?.name:currentTitle}</h1>{/if}
  {/if}
  {#snippet page()}
  <main class="single" class:mail-page={screen === "mailbox" && !settingsMode} class:domains-page={screen === "domains"} class:landing-page={screen === "landing" || screen === "legal"} class:auth-page={screen === "login" || screen === "signup" || screen === "invite" || screen === "billingReturn"}>
    <article aria-busy={busy} class:wide class:full>
      {#snippet accountDomainPicker()}
        <div class="account-domain-picker">{@render domainScope("field")}</div>
      {/snippet}
      {#if screen === "allAccounts"}
        {@render accountDomainPicker()}
      {/if}
      {#if selected && (screen === "accounts" || screen === "account")}
        <DomainHeader {act} domain={selected} action={accountDomainPicker}
          createAccount={() => go("account")} {t} disabled={busy}/>
      {/if}
      {#snippet credentialForm()}
      <form
        onsubmit={(e) => {
          e.preventDefault();
          void act(submit);
        }}
      >
        {#if screen === "login" || screen === "setup"}
          <Field
            label={t("contactEmail")}
            type="email"
            bind:value={login}
            autocomplete="username"
            disabled={busy}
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
        {:else if screen === "domain"}<DomainNameField hint={t("domainFormatRule")} label={t("domainName")} bind:value={name} disabled={busy}/>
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
          <p class="signup-prompt">{t("signupPrompt")} <button type="button" disabled={busy} onclick={() => { error = ""; screen = "signup"; }}>{t("signupLink")}</button></p>
        {:else if screen === "setup"}
          {#if error}<DesignMessage error text={t(error)}/>{/if}
          <Button type="submit" size="large" width="fill" disabled={busy}>{t(busy ? "loading" : "createAdmin")}</Button>
          <p class="setup-note">{t("setupNote")}</p>
        {:else}
        <div class="actions" class:account-actions={screen === "account"}>
          <Button type="submit" disabled={busy || (screen === "domain" && !validDomainName(name))}>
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
      {:else if screen === "legal"}
        <LegalPage {t} {lang} doc={legalDoc}/>
      {:else if screen === "billingReturn"}
        <BillingReturn {t} mode={billingReturnMode}
          home={() => { history.replaceState(null, "", "/"); void act(initialize); }}
          signIn={() => { history.replaceState(null, "", "/"); go("login"); }}/>
      {:else if screen === "landing"}
        <Landing {t} login={() => openLandingAction("login")} signup={() => openLandingAction("signup")}>
          {#snippet headerPreferences()}
            {@render languageMenu("quiet")}
          {/snippet}
        </Landing>
      {:else if screen === "login"}
        <AuthPanel brand={t("product")} icon="signIn" title={t("signIn")}
          notice={passwordChanged ? t("securityChanged") : undefined} error={error ? t(error) : undefined}>
          {@render credentialForm()}
        </AuthPanel>
      {:else if screen === "invite"}
        <AuthPanel brand={t("product")} title={t("accountStep")} description={t("inviteAccept")} error={error ? t(error) : undefined}>
          <form onsubmit={event => { event.preventDefault(); void act(acceptInvite); }}>
            <Field label={t("domainName")} value={inviteDomain} readOnly required={false}/>
            <Field label={t("localPart")} bind:value={name} disabled={busy}/>
            <Password label={t("password")} show={t("showPassword")} hide={t("hidePassword")}
              autocomplete="new-password" bind:value={newPassword} disabled={busy}/>
            <Button type="submit" disabled={busy}>{t("create")}</Button>
          </form>
        </AuthPanel>
      {:else if screen === "signup"}
        <AuthPanel brand={t("product")} icon="accounts" title={t("signupLink")}
          error={error ? t(error) : undefined}>
          {#if cloudEnabled()}<SsoButtons {t} {busy} googleOnly />{/if}
          <SignUpForm {t} {busy} {act} back={() => { error = ""; screen = "login"; }}
            done={async (name, secret) => {
              login = name;
              password = secret;
              screen = "login";
              await submit();
            }}/>
        </AuthPanel>
      {:else if screen === "setup"}<div class="setup">
          <header>
            <h1>{t("adminStep")}</h1>
            <p>{t(localAdminRequired ? "localAdminRequired" : "adminHelp")}</p>
          </header>
          {#if !localAdminRequired}{@render credentialForm()}{/if}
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
      {:else if screen==="connections" && customer}
        <PageTitle icon="dns" title={t("connectDomain")}/>
        {#key selected?.id}<DomainConnections {selected} domains={scopeDomains} {t} connected={async domain => {
          await openDomainDetail(domain);
          roles = await api("session");
          go("connections");
        }}/>{/key}
      {:else if screen==="domainDetail" && selectedSummary}
        <DomainOverview serverAdmin={!!roles?.server_admin} startDns={() => {
          if (dnsSetupDomain !== selectedSummary?.id) return false;
          dnsSetupDomain = null;
          return true;
        }} saved={() => openDomainDetail(selectedSummary!)} bind:domain={domains[selectedIndex]} {lang} {t} {busy} {act}
          refresh={async () => {
            await loadDomains();
            go("overview");
          }}>
          {#key selectedSummary.id}
            {@const domain = selectedSummary}
            {@const base = "domains/"+domain.id}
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
        {@render accountPreference(screen)}
      {:else if screen==="security" && roles}
        <PageTitle icon="security" title={t("securityMenu")}/>
        {@render accountControls("security")}
      {:else if screen==="users" && roles?.server_admin}
        <PageTitle icon="accounts" title={t("users")}/>
        <RegisteredUsers {t} {lang}/>
      {:else if screen==="storage" && roles?.server_admin}
        <DatabaseStorage {t} {lang}/>
      {:else if screen==="applications" && roles?.server_admin}
        <h2><HeadingLabel icon="applications" text={t("applications")}/></h2>
        <div class="page">
          <ServiceDnsSettings {t} {busy} {act}/>
          {#if isCloudSite()}
            <GatewaySettings {t} {busy} {act}/>
          {:else}
            <SsoSettings service="Google" {t} {busy} {act}/>
          {/if}
          <SsoSettings service="Apple" {t} {busy} {act}/>
          <SsoSettings service="GitHub" {t} {busy} {act}/>
          <PolarSettings {t} {busy} {act}/>
        </div>
      {:else if screen==="system" && roles?.server_admin}
        <SystemStatus {t} {lang} expired={()=>{roles=null;go("login")}}/>
      {:else if screen==="audit" && roles && auditPage}
        <AuditLog initial={auditPage} domains={scopeDomains} {lang} {t} {act} {busy}/>
      {:else if screen==="mailbox" && emptyMailbox && !roles?.client_mail_only}
        <EmptyMailbox {t} folders={mailTree} view={mailView}/>
      {:else if screen==="mailbox" && roles && domainMail && !mailboxNeedsDomain}
        {#key activeLabel}<AdminMailbox {activeLabel} login={roles.login} bind:this={adminMailbox} {t} {lang} initial={mailInitial} initialDomain={mailDomain} bind:view={mailView}/>{/key}
      {:else if screen==="mailbox" && roles?.client_mail_only}
        <PageTitle icon="mailbox" title={t("mailbox")}/>
        <p>{t("clientMailOnly")}</p>
      {:else if screen==="mailbox" && roles?.has_mailbox}
        {#key activeLabel}<Mailbox {activeLabel} login={roles.login} bind:this={userMailbox} {lang} {t} bind:folderId initial={mailInitial} bind:view={mailView} edit={v=>composing=v} expired={()=>{roles=null;go("login")}} />{/key}
      {:else if screen==="preferences" && roles}
        {@render accountControls(accountSetting)}
      {:else if screen==="forward" && roles}
        <PageTitle icon="send" title={t("forwardMenu")}/>
        {#if roles.has_mailbox}
          <ForwardPage {t} code={forwardCode} used={() => forwardCode = ""}/>
        {:else if customer}
          {@render domainScope("field")}
          {#if selected}
            {#key selected.id}<DomainForwarding domain={selected.id} {t}/>{/key}
          {:else}<p>{t(scopeDomains.length ? "selectDomainHint" : "emptyOwnDomains")}</p>{/if}
        {/if}
      {:else if screen==="overview" && roles}
        {#if selected && !roles.server_admin}{#key selected.id}<ReceiveBanner domain={selected.id} {t}/>{/key}{/if}
        <Overview {t} {lang} expired={()=>{roles=null;go("login")}}/>
      {:else if screen==="contacts" && roles}
        <PageTitle icon="contacts" title={contactTree.find(item => item.id === "contacts:" + activeGroup)?.text ?? t("contacts")}/>
        {#key JSON.stringify([contactScope, activeGroup])}<Contacts bind:this={contactsPage} {t} scope={contactScope} {activeGroup} contacts={contactRows} loadFailed={contactLoadFailed} saved={(scope, rows) => { if (scope === contactScope) { contactRows = rows; contactLoadFailed = false; } }}/>{/key}
      {:else if screen==="backups" && roles}
        <PageTitle icon="backups" title={t("backups")}/>
        <MailBackup {t}/>
      {:else if screen==="queue" && roles && queuePage}
        <MailQueue initial={queuePage} {t} {lang} {busy} {act}/>
      {:else if screen==="dns" && selected && dnsPlan}
        {#key selected.id}<DnsConfiguration serverAdmin={!!roles?.server_admin} {lang} initial={dnsPlan} domainId={selected.id} {t} {act} {busy}/>{/key}
      {:else if screen === "allAccounts"}<div class="stack">
          <PageTitle icon="accounts" title={t("accounts")}/>
          <AllAccounts {lang} domains={scopeDomains} {t} {busy} {act}
            create={(d) => act(async () => { await loadAccounts(d); go("account"); })}
            onDisabled={async () => { if (!roles?.server_admin) roles = await api("session"); }}/>
        </div>
      {:else if (screen === "accounts" || screen === "account") && selected}<div class="stack">
          <PageTitle icon="accounts" title={t("accounts")}/>
          {#if !selected.active}<p>{t("domainAccountsDisabled")}</p>{/if}
          {#key selected.id}<AccountTable {lang} bind:accounts {t} {busy} {act} refresh={()=>loadAccounts(selected!)}
            onDisabled={async () => { if (!roles?.server_admin) roles = await api("session"); }}/>{/key}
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
            {#if error}<DesignMessage error text={t(error)}/>{/if}
          </div>
        </dialog>
      {/if}
      {#if error && screen !== "account" && screen !== "login" && screen !== "signup" && screen !== "invite" && screen !== "setup"}<DesignMessage error text={t(error)}/>{/if}
    </article>
  </main>
  {/snippet}
  {#if settingsMode && roles}
    <Dialog bind:this={settingsDialog} --dialog-max-width="48rem" compact wide large headingIcon="settings" label={t("settingsMenu")} doneLabel={t("closeMenu")} ondismiss={dismissSettings}>
      <div class="app-settings">
        {#if mobileHeader.current}
          <Button variant="secondary" fieldStyle width="fill" icon={settingsNavOpen ? "chevronDown" : "chevronRight"}
            expanded={settingsNavOpen} onclick={() => settingsNavOpen = !settingsNavOpen}>{settingsTitle}</Button>
        {/if}
        {#if !mobileHeader.current || settingsNavOpen}
        <nav aria-label={t("settingsMenu")}>
          <span class="settings-group">{t("mySettings")}</span>
          <NavList dense items={personalSettings} current={settingsCurrent} label={t("mySettings")} disabled={busy} select={selectSetting}/>
          {#if manageSettings.length}
            {@const group = t(roles.server_admin ? "adminMenu" : managesDomains ? "domainManageMenu" : "moreMenu")}
            <span class="settings-group">{group}</span>
            <NavList dense items={manageSettings} current={settingsCurrent} label={group} disabled={busy} select={selectSetting}/>
          {/if}
        </nav>
        {/if}
        <section class="app-settings-pane" aria-label={settingsTitle}>
          {@render page()}
        </section>
      </div>
    </Dialog>
  {:else}
    {@render page()}
  {/if}
      {#if !roles && screen !== "setup" && screen !== "landing"}<div class="toolbar">{@render languageMenu("quiet", undefined, "center")}</div>{/if}
    </div>
  </div>
</div>

{#if wizard && addsDomains}
  <DomainWizard ownedDomains={scopeDomains} {t} initialLogin={scopeDomainsLoaded && !scopeDomains.length && !roles?.has_mailbox ? roles?.login : undefined} close={(domain, destination) => {
      wizard = false;
      if (!domain) {
        if (destination === "pending") {
          void openPersonalMailbox();
          notify(t("domainRequestSaved"), false);
        }
        return;
      }
      selected = domain;
      mailDomain = String(domain.id);
      void act(async () => {
        roles = await api("session");
        await loadDomains();
        while (next !== null && !domains.some(item => item.id === domain.id)) await loadDomains(true);
        selected = domains.find(item => item.id === domain.id) ?? domain;
        mailInitial = "Inbox";
        go("mailbox");
        notify(t("domainRegisteredForConnection").replace("{domain}", domain.name), false);
      });
    }}/>
{/if}

<style>
  .account-domain-picker { flex: 1 1 auto; inline-size: 100%; min-width: 0; }
  .account-domain-picker :global(.DesignDropdownButton.field) { min-width: 0; }
  .contact-sidebar { margin-block-start: var(--space-md); }
  /* 위 막대: 왼쪽 앱 이름, 가운데 메일 검색, 오른쪽 설정과 계정. 사이드바와 본문 위를 가로지른다. */
  .shell.framed { display: grid; grid-template-columns: auto minmax(0, 1fr); grid-template-rows: auto minmax(0, 1fr); }
  .app-header { grid-column: 1 / -1; display: flex; align-items: center; gap: var(--space-lg); min-height: calc(var(--app-header-height) + env(safe-area-inset-top, 0px)); padding: 0 var(--space-md); padding-top: env(safe-area-inset-top, 0px); background: var(--color-panel); border-bottom: var(--size-border) solid var(--color-divider); }
  .app-brand { flex: 1 1 0; display: flex; align-items: center; gap: var(--space-sm); min-width: 0; }
  .app-brand :global(.CrayonMark) { font-size: var(--text-body-bold-size); line-height: var(--text-body-bold-line); }
  .top-search { flex: 1 1 auto; max-width: calc(var(--space-xxxl) * 11); }
  .app-tools { min-width: 0; flex: 1 1 0; display: flex; justify-content: flex-end; align-items: center; gap: var(--space-xs); }
  .shell.framed > :global(.SideBar) { background: var(--color-background); border-inline-end: var(--size-border) solid var(--color-divider); }
  .sidebar-toggle { flex: none; }
  @media (max-width: 600px) {
    .shell.framed { grid-template-columns: minmax(0, 1fr); }
    .app-header { gap: var(--space-sm); padding-inline: var(--space-sm); }
    .sidebar-toggle { margin-inline-start: calc(0px - var(--space-sm)); }
    .app-header:has(.header-domain) { display: grid; grid-template-columns: minmax(0, 1fr) fit-content(60%) minmax(0, 1fr); }
    .header-domain { grid-column: 2; grid-row: 1; min-width: 0; max-width: 100%; }
    .header-domain :global(.DesignButton) { max-width: 100%; }
    .header-domain :global(.DesignMenu .text) { overflow: hidden; text-overflow: ellipsis; }
    .app-header:has(.header-domain) .app-tools { grid-column: 3; grid-row: 1; }
    .app-header:has(.header-domain) .top-search { grid-column: 1 / -1; grid-row: 2; }
    .app-brand :global(.CrayonMark .name) { display: none; }
  }
  /* 메일함은 위 막대 아래를 여백 없이 채운다. */
  :global(.scroll) > main.single.mail-page { padding: 0; }
  main.single.mail-page article.wide { width: 100%; max-width: none; padding: 0; }
  .app-settings { display: grid; min-height: 0; grid-template-columns: minmax(0, 13rem) minmax(0, 1fr); grid-template-rows: minmax(0, 1fr); gap: var(--space-md); }
  .app-settings > nav :global(.text) { white-space: normal; overflow-wrap: anywhere; }
  .app-settings > nav { min-width: 0; grid-template-columns: minmax(0, 1fr); overflow-x: hidden; overflow-y: auto; display: grid; align-content: start; gap: var(--space-xs); border-inline-end: var(--size-border) solid var(--color-divider); padding-inline-end: var(--space-sm); }
  .settings-group { padding: var(--space-xs) var(--space-sm); color: var(--color-text-secondary); font-size: var(--text-caption-size); font-weight: var(--text-body-bold-weight); }
  .settings-group:not(:first-child) { margin-top: var(--space-md); }
  .app-settings-pane { min-width: 0; min-height: 0; overflow: auto; overscroll-behavior: contain; }
  .app-settings-pane :global(.DesignCard),
  .app-settings-pane :global(.SketchCard > .frame) {
    border: 0;
    border-radius: 0;
    box-shadow: none;
  }
  .app-settings-pane :global(.DesignCard) { background: transparent; }
  .app-settings-pane :global(main.single) { min-height: 0; padding: 0; }
  .app-settings-pane :global(main.single article) { width: 100%; max-width: none; padding: 0; }
  @media (max-width: 600px) {
    .app-settings { grid-template-columns: minmax(0, 1fr); grid-template-rows: auto minmax(0, 1fr); gap: var(--space-sm); }
    .app-settings-pane,
    .app-settings > nav { grid-area: 2 / 1; }
    .app-settings > nav {
      align-self: start;
      z-index: 1;
      max-height: min(100%, 35dvh);
      box-sizing: border-box;
      overscroll-behavior: contain;
      padding: var(--space-sm);
      background: var(--color-surface-raised);
      border: var(--size-border) solid var(--color-divider);
      border-radius: var(--radius-md);
      box-shadow: var(--shadow-mid);
    }
  }
  /* 랜딩은 띠가 화면 가로 끝까지 닿고, 안쪽 폭은 Landing이 정한다. */
  :global(.scroll) > main.single.landing-page { padding: 0; }
  main.single.landing-page article { width: 100%; max-width: none; padding: 0; }
  main.single.landing-page article > :global(*) { max-width: none; }
  main.single.landing-page { align-content: start; background: var(--color-landing-ground); }

  .signup-prompt { margin: 0; text-align: center; color: var(--color-text-secondary); }
  .signup-prompt button { padding: 0; border: 0; background: transparent; color: var(--color-text); font: inherit; text-decoration: underline; cursor: pointer; }
  .signup-prompt button:disabled { opacity: var(--state-disabled); cursor: default; }
  .account-dialog > .dialog-body { min-height: 0; }
  .account-actions { justify-content: flex-end; }
  .account-dialog h2 { margin: 0; font-size: var(--text-title-size); }
</style>
