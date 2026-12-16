<script lang="ts">
  import DesignMessage from "../design/DesignMessage.svelte";
  import Dialog from "../design/DesignDialog.svelte";
  let savePrompt: Dialog;
  import MailHeading from "./MailHeading.svelte";
  import PageTitle from "../design/Widgets/PageTitle.svelte";
  import { onDestroy, untrack } from "svelte";
  import { api, ApiError } from "../services/api";
  import { attachmentSelectionError } from "./attachmentSelection";
  import SenderPicker from "./SenderPicker.svelte";
  import Button from "../design/DesignButton.svelte";
  import Editor from "../design/DesignDocumentEditor.svelte";
  import TextArea from "../design/DesignTextArea.svelte";
  import Dropdown from "../design/DesignDropdownButton.svelte";
  import Field from "../design/DesignTextField.svelte";
  import Icon from "../design/DesignIcon.svelte";
  let {
    draft,
    t,
    close,
  }: {
    draft: { attachments: FileInfo[]; id: number; revision: number; content: Content };
    t: (k: string) => string;
    close: (sent: boolean | null) => void;
  } = $props();
  type FileInfo = { id: number; name: string; bytes: number };
  type Content = {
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
  const initial = untrack(() => draft);
  const initialContent: Content = { ...initial.content, html: initial.content.html ?? "" };
  let content = $state<Content>({ ...initialContent });
  let revision = $state(initial.revision);
  let attachments = $state<FileInfo[]>(initial.attachments);
  let picker: HTMLInputElement;
  let dragging = $state(false);
  async function changeFiles(files: File[] = [], remove?: number) {
    if (busy || (!files.length && remove === undefined)) return;
    attachmentError = attachmentSelectionError(attachments, files);
    if (attachmentError) {
      picker.value = "";
      return;
    }
    busy = true;
    error = "";
    try {
      try {
        await flush();
      } catch (e) {
        report(e);
        return;
      }
      const path = "mail/drafts/" + draft.id + "/attachments";
      const apply = (updated: {revision: number; attachments: FileInfo[]}) => {
        revision = updated.revision;
        attachments = updated.attachments;
      };
      if (remove !== undefined) apply(await api(path + "/" + remove, "DELETE", {revision}));
      for (const file of files) {
        const query = new URLSearchParams({name:file.name, revision:String(revision)});
        apply(await api(path + "?" + query, "POST",file));
      }
    } catch (e) {
      if (e instanceof ApiError && e.code === "draft_conflict") report(e);
      else attachmentError = e instanceof ApiError ? e.code : "network";
    } finally {
      busy = false;
      picker.value = "";
    }
  }
  let saved = $state(JSON.stringify(initialContent)),
    current = $derived(JSON.stringify(content)),
    dirty = $derived(current !== saved);
  let failedSnapshot = $state<string>();
  let error = $state(""),
    attachmentError = $state(""),
    busy = $state(false),
    saving = $state(false),
    alive = true;
  let active: Promise<void> | undefined,
    timer: ReturnType<typeof setTimeout> | undefined;
  async function uploadImage(file: File): Promise<string> {
    const res = await api<{ url: string }>("mail/images", "POST", file);
    return res.url;
  }
  function report(e: unknown) {
    error = e instanceof ApiError ? e.code : "network";
  }
  async function flush() {
    while (active) await active;
    if (!dirty) return;
    const snapshot = current;
    saving = true;
    const request = api<{ revision: number }>(
      "mail/drafts/" + draft.id,
      "PUT",
      { revision, content: JSON.parse(snapshot) },
    ).then((result) => {
      revision = result.revision;
      saved = snapshot;
      if (failedSnapshot !== undefined) error = "";
      failedSnapshot = undefined;
    }).catch((cause) => {
      failedSnapshot = snapshot;
      throw cause;
    });
    active = request;
    try {
      await request;
    } finally {
      if (active === request) active = undefined;
      saving = false;
    }
  }
  $effect(() => {
    if (!dirty || busy || saving || current === failedSnapshot || error === "draft_conflict" || error === "draftCopyFilesChanged") return;
    timer = setTimeout(() => {
      void flush().catch(report);
    }, 650);
    return () => clearTimeout(timer);
  });
  onDestroy(() => {
    alive = false;
    clearTimeout(timer);
  });
  async function finish(send: boolean) {
    if (busy) return;
    busy = true;
    error = "";
    try {
      await flush();
      if (send)
        await api("mail/drafts/" + draft.id + "/send", "POST", { revision });
      if (alive) close(send);
    } catch (e) {
      report(e);
    } finally {
      busy = false;
    }
  }
  async function discard() {
    if (busy || !window.confirm(t("confirmDiscard"))) return;
    busy = true;
    try {
      if (active) await active;
      await api("mail/drafts/" + draft.id, "DELETE", { revision });
      close(null);
    } catch (e) {
      report(e);
    } finally {
      busy = false;
    }
  }
  async function keepCopy(textOnly = false) {
    if (busy) return;
    busy = true;
    try {
      if (textOnly) await api("mail/drafts", "POST", content);
      else await api("mail/drafts/" + draft.id + "/copy", "POST", {
        content, attachments: attachments.map(file => file.id),
      });
      close(false);
    } catch (e) {
      if (!textOnly && e instanceof ApiError && e.code === "draft_conflict") error = "draftCopyFilesChanged";
      else report(e);
    } finally {
      busy = false;
    }
  }
  function saveNow() {
    error = "";
    void flush().catch(report);
  }
  function shortcut(e: KeyboardEvent) {
    if (
      e.defaultPrevented ||
      e.isComposing ||
      e.keyCode === 229 ||
      e.ctrlKey === e.metaKey ||
      e.altKey ||
      e.shiftKey ||
      e.key.toLowerCase() !== "s"
    )
      return;
    e.preventDefault();
    if (busy || e.repeat) return;
    saveNow();
  }
  function unload(e: BeforeUnloadEvent) {
    if (dirty || saving) {
      e.preventDefault();
      e.returnValue = "";
    }
  }
</script>

<svelte:window onbeforeunload={unload} onkeydown={shortcut} />
<section class="compose document">
  <div class="list-head compose-heading">
    <MailHeading icon="compose" title={t("newMail")}>
      <div class="actions">
        <Button icon="send" disabled={busy || !(content.to.trim() || content.cc.trim() || content.bcc.trim())} onclick={() => finish(true)}>{t("sendMail")}</Button>
        <Button variant="plain" disabled={busy} onclick={discard}>{t("discardDraft")}</Button>
      </div>
    </MailHeading>
  </div>
  <div class="meta-rows">
    <div class="meta-row"><span aria-hidden="true">{t("fromMail")}</span><SenderPicker variant="quiet" bind:value={content.from} disabled={busy} {t}/></div>
    <div class="meta-row"><span aria-hidden="true">{t("toMail")}</span><Field label={t("toMail")} hideLabel bind:value={content.to} disabled={busy} required={false}/></div>
    <div class="meta-row"><span aria-hidden="true">{t("ccMail")}</span><Field label={t("ccMail")} hideLabel bind:value={content.cc} disabled={busy} required={false}/></div>
    <div class="meta-row"><span aria-hidden="true">{t("bccMail")}</span><Field label={t("bccMail")} hideLabel bind:value={content.bcc} disabled={busy} required={false}/></div>
  </div>
  <div class="subject"><Field label={t("subjectMail")} placeholder={t("subjectMail")} hideLabel bind:value={content.subject} disabled={busy} required={false}/></div>
    <Dropdown
      variant="quiet"
      size="small"
      label={t("bodyFormat")}
      selected={content.plain_text ? "plain" : "markdown"}
      options={[
        { value: "markdown", name: t("markdownFormat") },
        { value: "plain", name: t("plainFormat") },
      ]}
      change={(value) => (content.plain_text = value === "plain")}
      disabled={busy}
    />
  {#if content.plain_text}
    <TextArea
      label={t("plainBody")}
      bind:value={content.markdown}
      disabled={busy}
    />
  {:else}
    <Editor
      {t}
      initialHtml={initial.content.html}
      initialText={initial.content.html ? undefined : initial.content.markdown}
      bind:text={content.markdown}
      bind:html={content.html}
      {uploadImage}
      disabled={busy}
    />
  {/if}
  <section class="attachments-bar" aria-label={t("attachments")}>
    <input hidden multiple type="file" bind:this={picker} onchange={() => changeFiles(Array.from(picker.files ?? []))} />
    <!-- 점선 상자 전체가 파일 고르기 단추이자 끌어 놓는 곳이다. -->
    <button type="button" class="dropzone" class:over={dragging} aria-label={t("attachFiles")} title={t("attachFiles")}
      disabled={busy} onclick={() => picker.click()}
      ondragenter={(event) => { event.preventDefault(); dragging = true; }}
      ondragover={(event) => event.preventDefault()}
      ondragleave={() => (dragging = false)}
      ondrop={(event) => { event.preventDefault(); dragging = false; void changeFiles(Array.from(event.dataTransfer?.files ?? [])); }}>
      <Icon name="upload" />
    </button>
    {#each attachments as file (file.id)}
      <div class="actions"><span>{file.name}</span>
        <Button variant="plain" size="small" disabled={busy} onclick={() => changeFiles([],file.id)}>{t("removeAttachment")}</Button>
      </div>
    {/each}
  </section>
  {#if error || attachmentError}<DesignMessage error text={t(error || attachmentError)}/>{/if}
  <div class="footer-actions">
    <div class="actions">
      <Button variant="secondary" disabled={busy} onclick={() => savePrompt.open()}>{t("saveClose")}</Button>
    </div>
  </div>
  {#if error}
    <div class="actions">
      {#if error === "storage_full" && dirty && failedSnapshot !== undefined}
        <Button variant="secondary" disabled={busy || saving} onclick={saveNow}>{t("retryDraftSave")}</Button>
      {/if}
      <Button variant="secondary" disabled={busy} onclick={() => keepCopy()}>{t("saveCopy")}</Button>
      {#if attachments.length || error === "not_found"}
        <Button variant="plain" disabled={busy} onclick={() => keepCopy(true)}>{t("saveTextCopy")}</Button>
      {/if}
      <Button variant="plain" disabled={busy} onclick={() => { if (!dirty || window.confirm(t("dropEdits"))) close(false); }}>{t("back")}</Button>
    </div>
  {/if}
</section>

<Dialog bind:this={savePrompt} compact label={t("confirmSaveDraft")} doneLabel={t("closeMenu")}>
  <div class="actions prompt-actions">
    <Button variant="plain" onclick={() => savePrompt.close()}>{t("draftAnswerNo")}</Button>
    <Button onclick={() => { savePrompt.close(); void finish(false); }}>{t("draftAnswerYes")}</Button>
  </div>
</Dialog>

<style>
  .prompt-actions { justify-content: flex-end; }
  .document {
    display: grid;
    gap: var(--space-md);
    min-width: 0;
    padding: var(--space-xl);
    background: transparent;
  }
  .meta-rows {
    display: grid;
  }
  .meta-row {
    display: grid;
    grid-template-columns: calc(var(--space-lg) * 5) minmax(0, 1fr);
    align-items: center;
    gap: var(--space-sm);
    border-bottom: var(--size-border) solid var(--color-divider);
    min-height: var(--size-hit-touch);
  }
  .meta-row > span {
    color: var(--color-text-secondary);
  }
  .meta-row :global(.control),
  .subject :global(.control) {
    border-color: transparent;
    background: transparent;
  }
  .subject :global(input) {
    font-size: var(--text-display-size);
    font-weight: var(--text-display-weight);
  }
  .attachments-bar {
    display: grid;
    gap: var(--space-xs);
  }
  .dropzone {
    display: grid;
    place-items: center;
    min-height: calc(var(--space-xxxl) * 2);
    border: var(--size-border) dashed var(--color-border-strong);
    border-radius: var(--radius-lg);
    background: transparent;
    color: var(--color-text-secondary);
    cursor: pointer;
  }
  .dropzone :global(svg) {
    width: var(--size-icon-large);
    height: var(--size-icon-large);
  }
  .dropzone:hover:not(:disabled),
  .dropzone.over {
    border-color: var(--color-primary);
    color: var(--color-primary);
    background: var(--color-selected);
  }
  .dropzone:focus-visible {
    outline: var(--size-focus-ring) solid var(--color-primary);
    outline-offset: var(--size-focus-ring);
  }
  .dropzone:disabled {
    cursor: default;
    opacity: 0.5;
  }
  .footer-actions {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: flex-end;
    gap: var(--space-sm);
    border-top: var(--size-border) solid var(--color-divider);
    padding-top: var(--space-lg);
  }
  .actions {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-sm);
  }
  @media (max-width: 600px) {
    .document {
      padding: var(--space-md);
    }
  }
</style>
