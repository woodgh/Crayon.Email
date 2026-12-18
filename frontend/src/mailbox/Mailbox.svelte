<script lang="ts">
  import DesignMessage from "../design/DesignMessage.svelte";
  let labelEditor = $state<MessageLabels>();
  import { matchesLabel, readLabels } from "./mail-labels";
  import SpamAction from "./SpamAction.svelte";
  import MessageLabels from "./MessageLabels.svelte";
  import MailHeading from "./MailHeading.svelte";
  import "./outlook.css";
  import MailReaderLoading from "./MailReaderLoading.svelte";
  import { pullToRefresh } from "./pullToRefresh";
  import MailSplit from "./MailSplit.svelte";
  import Icon from "../design/DesignIcon.svelte";
  import PageTitle from "../design/Widgets/PageTitle.svelte";
  import { dayBoundary, flagFilters, type FlagSelection } from "./search";
  import { onMount } from "svelte";
  import { api, ApiError } from "../services/api";
  import TextArea from "../design/DesignTextArea.svelte";
  import ClientSettings, { type Destination, type Settings } from "./ClientSettings.svelte";
  import MailBodyFrame from "./MailBodyFrame.svelte";
  import Composer from "./Composer.svelte";
  import Field from "../design/DesignTextField.svelte";
  import Dropdown from "../design/DesignDropdownButton.svelte";
  import MailLoadMore from "./MailLoadMore.svelte";
  import { groupMailByDay } from "./mailDays";
  import MailDateDivider from "./MailDateDivider.svelte";
  import MailRecipients from "./MailRecipients.svelte";
  import MailRow from "../design/Widgets/MailRow.svelte";
  import Button from "../design/DesignButton.svelte";
  let {
    activeLabel,
    login,
    lang,
    t,
    folderId = $bindable<number | undefined>(),
    expired,
    edit,
    initial,
    view = $bindable(),
  }: {
    activeLabel: string;
    login: string;
    lang: string;
    t: (key: string) => string;
    folderId?: number;
    expired: () => void;
    edit: (open: boolean) => void;
    /** 처음 열 때 보일 화면: "compose"(새 메일) 또는 폴더 이름(Inbox, Sent, Drafts …). */
    initial?: string;
    /** 지금 보이는 화면("compose" 또는 폴더 이름). 바깥 메뉴의 현재 표시에 쓴다. */
    view?: string;
  } = $props();
  type Attachment = { id: number; name: string };
  let recipients = $state<{to:string[];cc:string[]} | null>(null);
  let attachments = $state<Attachment[]>([]);
  type Folder = { id: number; name: string; unread: number; messages: number };
  type Message = {
    uid: number;
    flags: number;
    subject: string | null;
    from_name: string | null;
    from_address: string | null;
    internal_date: number;
  };
  type DmarcCheck = { status: string; domain: string | null; policy: string | null };
  type SpfCheck = { identity: "helo" | "mail_from"; domain: string | null; status: string };
  type DkimCheck = { status: string; domain: string | null };
  type Page = { items: Message[]; next: number | null };
  let folders = $state<Folder[]>([]),
    folder = $state<Folder | null>(null),
    items = $state<Message[]>([]),
    next = $state<number | null>(null);
  let selected = $state<Message | null>(null),
    dkim = $state<DkimCheck[] | null>(null),
    dmarc = $state<DmarcCheck | null>(null),
    spf = $state<SpfCheck | null>(null),
    text = $state<string | null>(null),
    html = $state<string | null>(null),
    linkWarnings = $state<[string, string][]>([]),
    hasImages = $state(false),
    showImages = $state(false),
    formatted = $state(false),
    busy = $state(false),
    error = $state("");
  let pane = $state<"folders" | "list" | "preview">("list");
  let folderEditor = $state<"create" | "rename" | null>(null),
    name = $state(""),
    destination = $state("");
  const emptyFilters = () => ({ query: "", sender: "", recipient: "", start: "", end: "", read: "", starred: "", answered: "", draft: "", deleted: "" });
  let filters = $state(emptyFilters()), filtersOpen = $state(false), searchOpen = $state(false);
  const folderIcon = (name?: string) =>
    name === "Sent" ? "send" : name === "Drafts" ? "audit" : name === "Archive" ? "backups" : name === "Trash" ? "trash" : name === "Spam" ? "security" : "mailbox";
  type Search = FlagSelection & {query: string; sender: string; recipient: string; since?: number; before?: number};
  let applied = $state<Search | null>(null);
  let visibleItems = $derived(items.filter((m) =>
    flagFilters.every(({key, bit}) => applied?.[key] === undefined || Boolean(m.flags & bit) === applied[key])
  ));
  async function applySearch() {
    if (!folder) return;
    const since = dayBoundary(filters.start);
    const before = dayBoundary(filters.end, true);
    if ((since !== undefined && !Number.isFinite(since)) ||
        (before !== undefined && !Number.isFinite(before)) ||
        (since !== undefined && before !== undefined && since >= before)) {
      error = "searchDateOrder";
      return;
    }
    const query = filters.query.trim();
    const sender = filters.sender.trim();
    const recipient = filters.recipient.trim();
    const flags: FlagSelection = {};
    for (const {key} of flagFilters) {
      if (filters[key]) flags[key] = filters[key] === "yes";
    }
    applied = query || sender || recipient || filters.start || filters.end || Object.keys(flags).length
      ? {query, sender, recipient, since, before, ...flags}
      : null;
    await list(folder);
  }
  let path = $derived("mail/folders/" + folder?.id + "/messages");
  const defaults = ["Inbox", "Sent", "Drafts", "Archive", "Spam", "Trash"];
  const folderName = (name: string) =>
    defaults.includes(name) ? t("folder" + name) : name;
  async function act(fn: () => Promise<void>) {
    if (busy) return;
    busy = true;
    error = "";
    try {
      await fn();
    } catch (e) {
      if (e instanceof ApiError && e.status === 401) expired();
      else error = e instanceof ApiError ? e.code : "network";
    } finally {
      busy = false;
    }
  }
  async function list(f: Folder, more = false) {
    if (folder?.id !== f.id || folder.name !== f.name) folderEditor = null;
    if (folder?.id !== f.id) {
      filters = emptyFilters();
      applied = null;
      filtersOpen = false;
    }
    if (!more) {
      destination = "";
      folder = f;
      folderId = f.id;
      items = [];
      next = null;
      selected = null;
      text = null;
      pane = "list";
    }
    const base = "mail/folders/" + f.id + "/messages";
    let cursor = more ? next : null;
    const matches: Message[] = [];
    do {
      const suffix = "?limit=10" + (cursor == null ? "" : "&after=" + cursor);
      const page: Page = applied
        ? await api<Page>(base + "/search" + suffix, "POST", applied)
        : await api<Page>(base + suffix);
      matches.push(...page.items.filter(item => matchesLabel(login, f.id, item.uid, activeLabel)));
      cursor = page.next;
    } while (activeLabel && !matches.length && cursor != null);
    items = more ? [...items, ...matches] : matches;
    next = cursor;
    if (!more && !applied && f.name === "Drafts") await loadDrafts();
  }
  function refreshList() { if (!busy) return act(refresh); }
  async function refresh() {
    const rows = await api<Folder[]>("mail/folders");
    folders = rows;
    const target =
      (folder ? undefined : folders.find((f) => f.name === initial)) ??
      folders.find((f) => f.id === (folder?.id ?? folderId)) ??
      folders.find((f) => f.name === "Inbox") ??
      folders[0];
    if (target) await list(target);
  }
  async function flag(m: Message, flag: "read" | "flagged", enabled: boolean) {
    await api(path + "/" + m.uid + "/flags", "PUT", { flag, enabled });
    const mask = flag === "read" ? 1 : 4;
    if (flag === "read" && folder && Boolean(m.flags & 1) !== enabled)
      folder.unread += enabled ? -1 : 1;
    m.flags = enabled ? m.flags | mask : m.flags & ~mask;
  }
  let previewLoading = $state(false);
  async function openMessage(m: Message) {
    attachments = [];
    selected = m;
    recipients = null;
    dkim = null;
    dmarc = null;
    spf = null;
    html = null;
    linkWarnings = [];
    hasImages = false;
    showImages = false;
    formatted = false;
    text = null;
    pane = "preview";
    previewLoading = true;
    try {
      const body = await api<{ recipients?: {to:string[];cc:string[]}; text: string | null; html: string | null; has_external_images: boolean; link_warnings: [string, string][]; dkim: DkimCheck[] | null; spf: SpfCheck | null; dmarc: DmarcCheck | null }>(path + "/" + m.uid);
      recipients = body.recipients ?? null;
      dkim = body.dkim;
      spf = body.spf;
      dmarc = body.dmarc;
      text = body.text;
      html = body.html;
      hasImages = body.has_external_images;
      linkWarnings = body.link_warnings;
    } finally {
      previewLoading = false;
    }
    if (!(m.flags & 1)) await flag(m, "read", true);
    attachments = await api<Attachment[]>(path + "/" + m.uid + "/attachments");
  }
  function beginFolderEdit(mode: "create" | "rename") {
    name = mode === "rename" ? folder?.name ?? "" : "";
    folderEditor = mode;
  }
  async function saveFolder() {
    let id: number;
    if (folderEditor === "rename" && folder) {
      id = folder.id;
      await api("mail/folders/" + id, "PUT", {previous: folder.name, name});
    } else {
      const result = await api<{ id: number }>("mail/folders", "POST", { name });
      id = result.id;
    }
    folders = await api<Folder[]>("mail/folders");
    folderEditor = null;
    name = "";
    const f = folders.find((f) => f.id === id);
    if (f) await list(f);
  }
  async function deleteFolder() {
    if (!folder || !window.confirm(t("confirmFolderDelete").replace("{name}", () => folder!.name))) return;
    await api("mail/folders/" + folder.id, "DELETE", {name: folder.name});
    await refresh();
  }
  async function deletePermanently() {
    if (!selected || !window.confirm(t("confirmPermanentDelete"))) return;
    await api(path + "/" + selected.uid, "DELETE");
    await refresh();
  }
  async function fileMessage(action: "archive" | "trash" | "classification") {
    if (!selected) return;
    await api(path + "/" + selected.uid + "/" + action, "POST",
      action === "classification" ? {spam: folder?.name !== "Spam"} : undefined);
    await refresh();
  }
  /** 읽기 창 '더 보기' 목록: 자주 쓰지 않는 동작을 모은다. 복사는 고른 폴더로 바로 복사한다. */
  const moreOptions = $derived(selected ? [
    { value: "labels", name: t("assignMailLabels") },
    { value: "flag", name: t(selected.flags & 4 ? "unflag" : "flag") },
    ...(attachments.length ? [{ value: "forwardFiles", name: t("forwardFiles") }] : []),
    ...(folder?.name === "Drafts" ? [{ value: "editDraft", name: t("editDraftCopy") }] : []),
    ...folders.filter((f) => f.id !== folder?.id).map((f) => ({ value: "copy:" + f.id, name: t("copyMail") + " · " + folderName(f.name) })),
    { value: "download", name: t("downloadMail") },
  ] : []);
  function runMore(value: string) {
    const message = selected;
    if (!message) return;
    if (value === "labels") labelEditor?.open();
    else if (value === "flag") void act(() => flag(message, "flagged", !(message.flags & 4)));
    else if (value === "forwardFiles") void act(() => forward(true));
    else if (value === "editDraft") void act(copyImapDraft);
    else if (value.startsWith("copy:")) { destination = value.slice(5); void act(() => transfer("copy")); }
    else if (value === "download") {
      const link = document.createElement("a");
      link.href = "/api/" + path + "/" + message.uid + "/original";
      link.download = "message.eml";
      link.click();
    }
  }
  async function transfer(operation: "move" | "copy") {
    if (!folder || !selected || !destination) return;
    await api(path + "/" + selected.uid + "/transfer", "POST", {
      destination: Number(destination),
      operation,
    });
    await refresh();
  }
  type Draft = {
    attachments: { id: number; name: string; bytes: number }[];
    id: number;
    revision: number;
    content: {
      from?: string;
      to: string;
      cc: string;
      bcc: string;
      subject: string;
      markdown: string;
      html?: string;
      plain_text: boolean;
      references: string[];
    };
  };
  let draft = $state<Draft | null>(null),
    savedDrafts = $state<{ id: number; subject: string; updated: number }[]>([]),
    draftNext = $state<number | null>(null),
    notice = $state("");
  async function loadDrafts(more = false) {
    const page = await api<{
      items: { id: number; subject: string; updated: number }[];
      next: number | null;
    }>("mail/drafts?limit=10" + (more ? "&after=" + draftNext : ""));
    savedDrafts = more ? [...savedDrafts, ...page.items] : page.items;
    draftNext = page.next;
  }
  async function compose(id?: number) {
    openDraft(
      id
        ? await api<Draft>("mail/drafts/" + id)
        : await api<Draft>("mail/compose", "POST"),
    );
  }
  /** 오늘 받은 메일은 시각만, 그 전은 날짜만 짧게 쓴다. */
  function shortTime(seconds: number) {
    const date = new Date(seconds * 1000);
    return date.toDateString() === new Date().toDateString()
      ? date.toLocaleTimeString(lang, {hour: "numeric", minute: "2-digit"})
      : date.toLocaleDateString(lang, {month: "short", day: "numeric"});
  }
  async function reply(all: boolean) {
    if (selected)
      openDraft(
        await api<Draft>(path + "/" + selected.uid + "/reply", "POST", { all }),
      );
  }
  async function copyImapDraft() {
    if (selected) openDraft(await api<Draft>(path + "/" + selected.uid + "/draft-copy", "POST"));
  }
  async function forward(includeFiles = false) {
    if (selected)
      openDraft(
        await api<Draft>(path + "/" + selected.uid + "/forward" + (includeFiles ? "?attachments=true" : ""), "POST"),
      );
  }
  function openDraft(result: Draft) {
    draft = result;
    edit(true);
    notice = "";
  }
  let clientSettings = $state<Settings | null>(null);
  let forwardDestination = $state<Destination>({enabled:false,verified:null,pending:null,expires_at:null});
  async function openClientSettings() {
    [clientSettings,forwardDestination] = await Promise.all([api<Settings>("mail/client-settings"),api<Destination>("mail/forward-destination")]);
    edit(true);
  }
  let signatureOpen = $state(false),
    originalSignature = "",
    signature = $state("");
  async function openSignature() {
    const result = await api<{ markdown: string }>("preferences/signature");
    originalSignature = result.markdown;
    signature = result.markdown;
    signatureOpen = true;
    edit(true);
    notice = "";
  }
  function closeSignature() {
    signatureOpen = false;
    edit(false);
    error = "";
  }
  async function saveSignature() {
    if (new TextEncoder().encode(signature).length > 8192) {
      error = "signatureTooLong";
      return;
    }
    await api("preferences/signature", "PUT", {
      previous: originalSignature,
      markdown: signature,
    });
    closeSignature();
    notice = "signatureSaved";
  }
  function closeEditor(sent: boolean | null) {
    draft = null;
    edit(false);
    notice = sent ? "mailSubmitted" : "";
    void act(refresh);
  }
  /** 바깥(사이드바)에서 새 메일 또는 폴더를 연다. */
  /** 도메인 연결을 마친 뒤 '휴대폰·메일 앱에 추가'로 들어올 때 부른다. */
  export function showClientSettings() {
    return act(openClientSettings);
  }
  /** 위쪽 검색 막대에서 부른다. 지금 폴더에서 낱말로 찾고, 빈 낱말이면 검색을 지운다. */
  export function search(query: string) {
    filters = { ...emptyFilters(), query };
    // 낱말 검색은 위쪽 막대에서 끝난다. 자세한 조건은 목록의 돋보기 단추로 연다.
    searchOpen = false;
    filtersOpen = false;
    return act(applySearch);
  }
  export function open(name: string) {
    if (name === "compose") return void act(() => compose());
    selected = null;
    if (draft) { draft = null; edit(false); }
    const f = folders.find((x) => x.name === name);
    if (f) void act(() => list(f));
  }
  $effect(() => {
    view = draft ? "compose" : folder?.name;
  });
  onMount(() => {
    void act(async () => {
      await refresh();
      if (initial === "compose") await compose();
    });
    return () => edit(false);
  });
</script>

<div class="stack mailbox-page" aria-busy={busy}>
  <PageTitle title={t("mailbox")}/>
  {#if notice}<DesignMessage text={t(notice)}/>{/if}
  {#if clientSettings}
    <ClientSettings
      {lang} settings={clientSettings} bind:destination={forwardDestination} {busy} {act} {error}
      {t}
      close={() => {
        clientSettings = null;
        edit(false);
      }}
    />
  {:else if signatureOpen}
    <div class="signature">
      <h2>{t("signature")}</h2>
      <TextArea
        label={t("signatureBody")}
        rows={6}
        bind:value={signature}
        disabled={busy}
      />
      <div class="actions">
        <Button disabled={busy} onclick={() => act(saveSignature)}>{t("saveSignature")}</Button>
        <Button variant="secondary" disabled={busy} onclick={closeSignature}>{t("cancelSignature")}</Button>
      </div>
      {#if error}<DesignMessage error text={t(error)}/>{/if}
    </div>
  {:else if draft}<Composer {draft} {t} close={closeEditor} />
  {:else}
    <!-- 모든 메일함이 동일한 아웃룩 2단 분할 스타일(outlook.css)을 사용한다. -->
    <MailSplit selected={!!selected} label={folder ? folderName(folder.name) : t("mailbox")}>
      {#snippet messageList()}
      <section use:pullToRefresh={refreshList} class="list-pane" aria-live="polite" aria-label={folder ? folderName(folder.name) : t("mailbox")}>
        <div class="list-head">
          <MailHeading icon={folderIcon(folder?.name)} title={readLabels(login).find(label => label.id === activeLabel)?.name || (folder ? folderName(folder.name) : t("mailbox"))}
            navigation={{selected: String(folder?.id ?? ""), options: folders.map(f => ({value: String(f.id), name: folderName(f.name), icon: folderIcon(f.name)})), disabled: busy, change: id => { const f = folders.find(item => String(item.id) === id); if (f) void act(() => list(f)); }}}>
          <div class="head-tools">
            <Button variant="plain" size="small" icon="search" label={t("searchMail")} pressed={searchOpen} disabled={busy}
              onclick={() => (searchOpen = !searchOpen)}/>
            <Button variant="plain" size="small" icon="refresh" label={t("refreshMail")} disabled={busy}
              onclick={refreshList}/>
          </div>
          </MailHeading>
        </div>
        {#if searchOpen && folder}
          <form class="search-form" onsubmit={(event) => { event.preventDefault(); void act(applySearch); }}>
            <div class="query">
              <Field label={t("searchFolder")} hideLabel placeholder={t("searchFolder")} leadingIcon="search" bind:value={filters.query} required={false} disabled={busy} />
              <Button variant="secondary" size="small" disabled={busy} expanded={filtersOpen} onclick={() => (filtersOpen = !filtersOpen)}>{t("searchFilters")}</Button>
              <Button type="submit" size="small" disabled={busy}>{t("searchMail")}</Button>
            </div>
            {#if filtersOpen}
              <div class="filter-grid">
                <Field label={t("searchSender")} bind:value={filters.sender} required={false} disabled={busy} />
                <Field label={t("searchRecipient")} bind:value={filters.recipient} required={false} disabled={busy} />
                <Field label={t("searchStart")} type="date" bind:value={filters.start} required={false} disabled={busy} />
                <Field label={t("searchEnd")} type="date" bind:value={filters.end} required={false} disabled={busy} />
                {#each flagFilters as flag (flag.key)}
                  <Dropdown label={t(flag.label)} selected={filters[flag.key]} change={(v) => (filters[flag.key] = v)} disabled={busy}
                    options={[{value:"", name:t(flag.any)},{value:"yes", name:t(flag.yes)},{value:"no", name:t(flag.no)}]} />
                {/each}
              </div>
            {/if}
            {#if applied}
              <Button variant="plain" size="small" disabled={busy} onclick={() => act(async () => { filters = emptyFilters(); await applySearch(); })}>{t("clearSearch")}</Button>
            {/if}
          </form>
        {/if}
        {#if error}
          <div class="pane-error"><DesignMessage error text={t(error)}/><Button onclick={() => act(refresh)}>{t("retry")}</Button></div>
        {:else if !busy || items.length || savedDrafts.length}
          {#if folder?.name === "Drafts" && !applied && !activeLabel && savedDrafts.length}
            {#each groupMailByDay(savedDrafts, d => d.updated) as group}
            <ul class="messages">
              <MailDateDivider date={group.date} {lang}/>
              {#each group.items as d (d.id)}
                <li><MailRow icon="audit" primary={d.subject || t("noSubject")} secondary={t("folderDrafts")}
                  time={shortTime(d.updated)} datetime={new Date(d.updated * 1000).toISOString()} onclick={() => act(() => compose(d.id))}/></li>
              {/each}
            </ul>
            {/each}
            {#if draftNext && !busy}<MailLoadMore label={t("loading")} load={() => void act(() => loadDrafts(true))}/>{/if}
          {/if}
          {#if visibleItems.length}
            {#each groupMailByDay(visibleItems, m => m.internal_date) as group}
            <ul class="messages">
              <MailDateDivider date={group.date} {lang}/>
              {#each group.items as m (m.uid)}
                {@const sender = m.from_name ?? m.from_address ?? t("unknownSender")}
                <li class:selected={selected?.uid === m.uid}><MailRow
                  icon={folderIcon(folder?.name)}
                  avatar={sender}
                  unread={!(m.flags & 1)}
                  primary={sender}
                  secondary={m.subject || t("noSubject")}
                  time={shortTime(m.internal_date)}
                  datetime={new Date(m.internal_date * 1000).toISOString()}
                  onclick={() => act(() => openMessage(m))}>
                  {#if folder}<MessageLabels {login} {t} mailbox={folder.id} uid={m.uid}/>{/if}
                </MailRow>
                </li>
              {/each}
            </ul>
            {/each}

          {:else if !(folder?.name === "Drafts" && !applied && !activeLabel && savedDrafts.length)}
            <p class="folder-empty">{t(applied ? "noMailMatches" : "emptyFolder")}</p>
          {/if}
          {#if next && folder && !busy}<MailLoadMore label={t("loading")} load={() => void act(() => list(folder!, true))}/>{/if}
        {/if}
      </section>
      {/snippet}
      {#snippet reader()}
      <section class="reading-pane" aria-label={t("message")}>
        {#if selected}
          <div class="reader-tools" role="toolbar" aria-label={t("message")}>
            <span class="mobile-back"><Button size="small" variant="plain" icon="chevronLeft" disabled={busy} onclick={() => { selected = null; pane = "list"; }}>{t("back")}</Button></span>
            {#if folder}<MessageLabels {login} {t} mailbox={folder.id} uid={selected.uid} bind:this={labelEditor} editable/>{/if}
            <Button size="small" variant="plain" icon="reply" iconOnCompact showDesktopIcon label={t("replyMail")} disabled={busy} onclick={() => act(() => reply(false))}>{t("replyMail")}</Button>
            <Button size="small" variant="plain" icon="replyAll" iconOnCompact showDesktopIcon label={t("replyAllMail")} disabled={busy} onclick={() => act(() => reply(true))}>{t("replyAllMail")}</Button>
            <Button size="small" variant="plain" icon="forward" iconOnCompact showDesktopIcon label={t("forwardText")} disabled={busy || text === null} onclick={() => act(() => forward())}>{t("forwardText")}</Button>
            <span class="tool-divider" aria-hidden="true"></span>
            {#if folder?.name !== "Archive"}
              <Button size="small" variant="plain" icon="archive" iconOnCompact showDesktopIcon label={t("archiveMessage")} disabled={busy} onclick={() => act(() => fileMessage("archive"))}>{t("archiveAction")}</Button>
            {/if}
            {#if folder?.name === "Spam"}
              <Button size="small" variant="plain" icon="security" iconOnCompact showDesktopIcon label={t("notSpam")} disabled={busy} onclick={() => act(() => fileMessage("classification"))}>{t("notSpam")}</Button>
            {:else}
              {#key path + "/" + selected.uid}<SpamAction {t} path={path + "/" + selected.uid} sender={selected.from_address} subject={selected.subject} disabled={busy} changed={refresh}/>{/key}
            {/if}
            {#if folder?.name !== "Trash"}
              <Button size="small" variant="plain" icon="trash" iconOnCompact showDesktopIcon label={t("mailDelete")} destructive disabled={busy} onclick={() => act(() => fileMessage("trash"))}>{t("mailDelete")}</Button>
            {:else}
              <Button size="small" variant="plain" icon="trash" iconOnCompact showDesktopIcon label={t("permanentDelete")} destructive disabled={busy} onclick={() => act(deletePermanently)}>{t("permanentDelete")}</Button>
            {/if}
            <Dropdown size="small" variant="quiet" icon="moveTo" menuAlign="start" displayValue={t("moveMail")} label={t("moveMail")} selected=""
              options={folders.filter((f) => f.id !== folder?.id).map((f) => ({ value: String(f.id), name: folderName(f.name) }))}
              disabled={busy} change={(v) => { destination = v; void act(() => transfer("move")); }}/>
            <Button size="small" variant="plain" icon="mailbox" iconOnCompact showDesktopIcon label={t(selected.flags & 1 ? "markUnread" : "markRead")} disabled={busy} onclick={() => act(() => flag(selected!, "read", !(selected!.flags & 1)))}>{t(selected.flags & 1 ? "markUnread" : "markRead")}</Button>
            <Dropdown size="small" variant="quiet" menuAlign="end" label={t("moreMenu")} selected=""
              options={moreOptions} disabled={busy} change={runMore}>
              {#snippet triggerContent()}<Icon name="more"/>{/snippet}
            </Dropdown>
          </div>
          <header class="reader-head">
            <h2 class="subject">{selected.subject || t("noSubject")}</h2>
            <strong>{selected.from_name ? `${selected.from_name} <${selected.from_address ?? ""}>` : (selected.from_address ?? t("unknownSender"))}</strong>
            <MailRecipients {recipients} {t}/>
            <div class="reader-meta"><time datetime={new Date(selected.internal_date * 1000).toISOString()}>{new Date(selected.internal_date * 1000).toLocaleString(lang)}</time></div>
          </header>
          {#if dmarc}
            <details>
              <summary>{t("inboundDmarcTitle")}</summary>
              <p>{dmarc.domain ? dmarc.domain + " · " : ""}{t("inboundDmarc_" + dmarc.status)}</p>
              {#if dmarc.policy}<p>{t("inboundDmarcPolicy")} · {dmarc.policy}</p>{/if}
            </details>
          {/if}
          {#if spf}
            <details>
              <summary>{t("inboundSpfTitle")}</summary>
              <p>{t("inboundSpf_" + spf.identity)}{spf.domain ? " · " + spf.domain : ""}</p>
              <p>{t("inboundSpf_" + spf.status)}</p>
            </details>
          {/if}
          {#if dkim}
            <details>
              <summary>{t("dkimSignatures")}</summary>
              {#each dkim as check}
                <p>{check.domain ? check.domain + " · " : ""}{t("inboundDkim_" + check.status)}</p>
              {:else}
                <p>{t("inboundDkimUnsigned")}</p>
              {/each}
            </details>
          {/if}
          {#if attachments.length}
            <div class="attachments" aria-label={t("attachments")}>
              <h3>{t("attachments")}</h3>
              <ul>
                {#each attachments as part}<li>
                    <a href={"/api/" + path + "/" + selected.uid + "/attachments/" + part.id} download={part.name}>{part.name}</a>
                  </li>{/each}
              </ul>
            </div>
          {/if}
          {#if linkWarnings.length}
            <div class="warnings" aria-label={t("linkHostWarning")}>
              <h3>{t("linkHostWarning")}</h3>
              <ul>
                {#each linkWarnings as [shown, actual]}
                  <li>{t("linkShownHost")} <bdi>{shown}</bdi> · {t("linkTargetHost")} <bdi>{actual}</bdi></li>
                {/each}
              </ul>
            </div>
          {/if}
          {#if html}
            <div class="actions">
              <Button size="small" variant="secondary" onclick={() => (formatted = !formatted)}>
                {t(formatted ? "showTextBody" : "showFormattedBody")}
              </Button>
              {#if formatted && hasImages}
                <Button size="small" variant="secondary" onclick={() => (showImages = !showImages)}>
                  {t(showImages ? "hideExternalImages" : "loadExternalImages")}
                </Button>
              {/if}
            </div>
          {/if}
          {#if formatted && html && hasImages && !showImages}<p class="meta">{t("externalImagePrivacy")}</p>{/if}
          {#if previewLoading}<MailReaderLoading label={t("loading")}/>{:else}
          <div class="reader-body">
            {#if formatted && html}<MailBodyFrame title={t("formattedBody")} {html}
              imageView={showImages ? "/api/" + path + "/" + selected.uid + "/image-view" : undefined} />
            {:else if text !== null}<pre class="body">{text}</pre>{:else if !busy && !error}<p>{t("previewUnavailable")}</p>{/if}
          </div>
          {/if}
        {/if}
      </section>
      {/snippet}
    </MailSplit>
  {/if}
</div>

<style>
  .head-tools,
  .actions {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: var(--space-xs);
  }
  .search-form {
    display: grid;
    gap: var(--space-sm);
    padding: var(--space-sm);
    border-bottom: var(--size-border) solid var(--color-divider);
  }
  .query {
    display: flex;
    align-items: center;
    gap: var(--space-sm);
    min-width: 0;
  }
  .query > :global(.field) {
    flex: 1;
  }
  .filter-grid {
    display: grid;
    gap: var(--space-sm);
    grid-template-columns: repeat(auto-fit, minmax(calc(var(--space-xxxl) * 4), 1fr));
  }
  .subject {
    margin: 0;
    font-size: var(--text-title-size);
    line-height: var(--text-title-line);
    font-weight: var(--text-title-weight);
  }
  .meta {
    margin: 0;
    color: var(--color-text-secondary);
  }
  .body {
    white-space: pre-wrap;
    overflow-wrap: anywhere;
    font: inherit;
    margin: 0;
    color: var(--color-text);
  }
  .signature {
    display: grid;
    gap: var(--space-lg);
  }
</style>
