<script lang="ts">
  import DomainClaim from "../domains/DomainClaim.svelte";
  let claimSecret = $state("");
  import { api } from "../services/api";
  import Button from "../design/DesignButton.svelte";
  import Field from "../design/DesignTextField.svelte";
  import Password from "../design/DesignPasswordField.svelte";
  import PasswordRule from "../design/Widgets/PasswordRule.svelte";
  import DomainNameField from "../domains/DomainNameField.svelte";
  let { t, busy, act, done, back }: {
    t: (key: string) => string;
    busy: boolean;
    /** 오류를 화면 위 알림으로 보여 주는 실행기. */
    act: (fn: () => Promise<void>) => Promise<void>;
    done: (login: string, password: string) => Promise<void>;
    back: () => void;
  } = $props();
  const MIN = 12;
  let domain = $state(""), local = $state(""),
    password = $state("");
  async function submit() {
    const suffix = domain.trim().toLowerCase().replace(/\.$/, "");
    const name = local.trim().toLowerCase() + "@" + suffix;
    await api("signup", "POST", { domain: suffix, login: name, password, claim_secret: claimSecret });
    const secret = password;
    password = "";
    await done(name, secret);
  }
</script>

<form onsubmit={(e) => { e.preventDefault(); void act(submit); }}>
  <DomainNameField label={t("domainName")} bind:value={domain}/>
  <DomainClaim {domain} {t} bind:secret={claimSecret}/>
  <Field label={t("localPart")} bind:value={local} suffixText={"@" + domain.trim().replace(/\.$/, "")} disabled={busy}/>
  <Password label={t("password")} show={t("showPassword")} hide={t("hidePassword")} bind:value={password}
    autocomplete="new-password" disabled={busy}>
    {#snippet hint()}<PasswordRule value={password} min={MIN} text={t("passwordHint")}/>{/snippet}
  </Password>
  <Button type="submit" size="large" width="fill"
    disabled={busy || !domain.trim() || !local.trim() || local.includes("@") || [...password].length < MIN}>{t(busy ? "loading" : "signUp")}</Button>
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
