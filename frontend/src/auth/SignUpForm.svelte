<script lang="ts">
  import { onDestroy, tick } from "svelte";
  import { api, ApiError } from "../services/api";
  import Button from "../design/DesignButton.svelte";
  import Field from "../design/DesignTextField.svelte";
  import Password from "../design/DesignPasswordField.svelte";
  import PasswordRule from "../design/Widgets/PasswordRule.svelte";
  /**
   * 로그인 화면의 가입 양식: 이메일 · 비밀번호. 도메인에 속하지 않는 개인 계정을 만들고,
   * 가입한 사람은 로그인한 뒤 자기 도메인을 추가해 관리한다.
   * 만들면 done(로그인 이름, 비밀번호)을 불러 바로 로그인하게 한다.
   */
  let { t, busy, act, done, back }: {
    t: (key: string) => string;
    busy: boolean;
    /** 오류를 화면 위 알림으로 보여 주는 실행기. */
    act: (fn: () => Promise<void>) => Promise<void>;
    done: (login: string, password: string) => Promise<void>;
    back: () => void;
  } = $props();
  const MIN = 12;
  let email = $state(""),
    password = $state("");
  let challenge = $state(""), code = $state("");
  let codeInput = $state<HTMLInputElement>();
  let focusCode = $state(false);
  $effect(() => {
    if (focusCode && codeInput && !busy) {
      const field = codeInput;
      void tick().then(() => field.focus());
      focusCode = false;
    }
  });
  let remaining = $state(0);
  let timer: ReturnType<typeof setInterval>;
  function waitToResend() {
    clearInterval(timer);
    const until = Date.now() + 60000;
    remaining = 60;
    timer = setInterval(() => {
      remaining = Math.max(0, Math.ceil((until - Date.now()) / 1000));
      if (!remaining) clearInterval(timer);
    }, 1000);
  }
  onDestroy(() => clearInterval(timer));
  async function sendCode() {
    if (remaining) return;
    const result = await api<{ challenge: string | null }>("signup/code", "POST", { login: email.trim().toLowerCase() });
    challenge = result.challenge ?? "";
    code = "";
    if (challenge) { waitToResend(); focusCode = true; }
  }
  function normalizeCode(value: string) {
    return value.normalize("NFKC").replace(/[\s-]/g, "");
  }
  function pasteCode(event: ClipboardEvent) {
    if (!challenge || busy || !codeInput || event.target !== codeInput || !event.clipboardData) return;
    const pasted = event.clipboardData.getData("text/plain");
    const start = codeInput.selectionStart ?? code.length;
    const end = codeInput.selectionEnd ?? start;
    const digits = normalizeCode(code.slice(0, start) + pasted + code.slice(end));
    if (!/^\d{6}$/.test(digits)) return;
    event.preventDefault();
    code = digits;
    void act(submit);
  }
  async function submit() {
    const name = email.trim().toLowerCase();
    if (!challenge) {
      if (remaining) return;
      await sendCode();
      if (challenge) return;
    }
    const digits = normalizeCode(code);
    if (challenge && !/^\d{6}$/.test(digits)) {
      focusCode = true;
      throw new ApiError("signupCodeInvalid", 400);
    }
    await api("signup", "POST", { login: name, password, challenge, code: digits });
    const secret = password;
    password = "";
    await done(name, secret);
  }
</script>

<form onpaste={pasteCode} onsubmit={(e) => { e.preventDefault(); void act(submit); }}>
  <Field label={t("contactEmail")} bind:value={email} type="email" autocomplete="email" disabled={busy || !!challenge}/>
  {#if challenge}
    <Field label={t("signupCodeLabel")} hint={t("signupCodeHint")} bind:value={code} bind:input={codeInput} inputmode="numeric" autocomplete="one-time-code" disabled={busy}/>
  {:else}
  <Password label={t("password")} show={t("showPassword")} hide={t("hidePassword")} bind:value={password}
    autocomplete="new-password" disabled={busy}>
    {#snippet hint()}<PasswordRule value={password} min={MIN} text={t("passwordHint")}/>{/snippet}
  </Password>
  {/if}
  <Button type="submit" size="large" width="fill"
    disabled={busy || (!challenge && remaining > 0) || !email.trim() || [...password].length < MIN}>{t(busy ? "loading" : "signUp")}{!challenge && remaining ? " (" + remaining + ")" : ""}</Button>
  {#if challenge}<Button disabled={busy || remaining > 0} onclick={() => act(sendCode)}>{t("forwardSendCode")}{remaining ? " (" + remaining + ")" : ""}</Button>{/if}
  <a class="back-link" href={busy ? undefined : "/"} aria-disabled={busy}
    onclick={event => { event.preventDefault(); if (!busy) back(); }}>{t("backToSignIn")}</a>
</form>

<style>
  .back-link { justify-self: center; color: var(--color-text); text-decoration: underline; }
  .back-link[aria-disabled="true"] { opacity: var(--state-disabled); }
  form {
    display: grid;
    gap: var(--space-md);
  }
</style>
