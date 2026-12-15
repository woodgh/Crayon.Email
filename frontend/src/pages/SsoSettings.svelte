<script lang="ts">
  import { onMount } from "svelte";
  import { api } from "../services/api";
  import Button from "../design/DesignButton.svelte";
  import Field from "../design/DesignTextField.svelte";
  import Password from "../design/DesignPasswordField.svelte";
  import Card from "../design/DesignCard.svelte";

  /** 서버 관리자의 SSO(OpenID Connect) 제공자 관리: 목록, 추가, 삭제와 등록할 Redirect URI. */
  let { service, t, busy, act }: {
    service: "Apple" | "Google" | "GitHub" | "SSO";
    t: (key: string) => string;
    busy: boolean;
    act: (fn: () => Promise<void>) => Promise<void>;
  } = $props();
  const standard = {
    Apple: { issuer: "https://appleid.apple.com", icon: "apple", title: "appleLoginTitle", help: "appleLoginHelp" },
    Google: { issuer: "https://accounts.google.com", icon: "google", title: "googleLoginTitle", help: "googleLoginHelp" },
    GitHub: { issuer: "https://github.com", icon: "github", title: "githubLoginTitle", help: "githubLoginHelp" },
    SSO: { issuer: "", icon: "security", title: "ssoLoginTitle", help: "ssoHelp" },
  } as const;
  const config = $derived(standard[service]);
  let name = $state(""), customIssuer = $state("");
  const issuer = $derived(config.issuer || customIssuer.trim().replace(/\/+$/, ""));
  const isBrandIssuer = (url: string) => url === standard.Apple.issuer || url === standard.Google.issuer || url === standard.GitHub.issuer;
  type Provider = { id: number; name: string; issuer: string; client_id: string };
  let providers = $state<Provider[] | null>(null),
    redirect = $state(""),
    copied = $state(false);
  let clientId = $state(""), secret = $state("");
  async function load() {
    const result = await api<{ providers: Provider[]; redirect_uri: string | null }>("system/sso");
    providers = result.providers.filter(provider => service === "SSO" ? !isBrandIssuer(provider.issuer) : provider.issuer === config.issuer);
    redirect = result.redirect_uri ?? "";
  }
  onMount(() => { void load().catch(() => act(load)); });
  async function add() {
    await api("system/sso", "POST", { name: service === "SSO" ? name.trim() : service, issuer, client_id: clientId.trim(), client_secret: secret });
    name = customIssuer = clientId = secret = "";
    await load();
  }
  async function remove(provider: Provider) {
    if (!confirm(t("ssoRemoveConfirm").replace("{name}", provider.name))) return;
    await api("system/sso/" + provider.id, "DELETE");
    await load();
  }
  async function copy() {
    await navigator.clipboard.writeText(redirect);
    copied = true;
    setTimeout(() => (copied = false), 1500);
  }
</script>

<div class="SsoSettings">
  <Card icon={config.icon} title={t(config.title)}>
  <p class="lead">{t(config.help)}</p>
  {#if redirect}<section class="redirect">
    <h2>{t("ssoRedirectUri")}</h2>
    <p class="note">{t("ssoRedirectHelp")}</p>
    <div class="uri"><code>{redirect}</code>
      <Button variant="plain" size="small" icon={copied ? "check" : "copy"} label={t("ssoCopy")} onclick={copy}/></div>
  </section>{/if}
  <section>
    <h2>{t("ssoProviders")}</h2>
    {#if providers && !providers.length}<p class="note">{t("ssoEmpty")}</p>
    {:else if providers}<ul>
      {#each providers as provider (provider.id)}
        <li><span class="text"><strong>{provider.name}</strong><small>{provider.issuer} · {provider.client_id}</small></span>
          <Button variant="plain" size="small" icon="trash" label={t("ssoRemove")} disabled={busy} onclick={() => act(() => remove(provider))}/></li>
      {/each}
    </ul>{/if}
  </section>
  {#if providers && (service === "SSO" || !providers.length)}<form onsubmit={(e) => { e.preventDefault(); void act(add); }}>
    {#if service === "SSO"}
      <Field label={t("ssoName")} bind:value={name} disabled={busy} hint={t("ssoNameHint")}/>
      <Field type="url" label={t("ssoIssuer")} bind:value={customIssuer} disabled={busy} hint={t("ssoIssuerHint")}/>
    {/if}
    <Field label={service === "Apple" ? "Services ID" : "Client ID"} bind:value={clientId} disabled={busy}/>
    <Password label="Client Secret" show={t("showPassword")} hide={t("hidePassword")} bind:value={secret} autocomplete="new-password" disabled={busy}/>
    <div><Button type="submit" disabled={busy || !clientId.trim() || !secret || (service === "SSO" && (!name.trim() || !issuer.startsWith("https://") || isBrandIssuer(issuer)))}>{t("ssoAdd")}</Button></div>
  </form>{/if}
  </Card>
</div>

<style>
  .SsoSettings, section, form {
    display: grid;
    gap: var(--space-md);
    min-width: 0;
  }
  .SsoSettings {
    gap: var(--space-xl);
    width: 100%;
  }
  h2 {
    margin: 0;
    font-size: var(--text-headline-size);
    line-height: var(--text-headline-line);
  }
  .lead, .note {
    margin: 0;
    color: var(--color-text-secondary);
  }
  .uri {
    display: flex;
    align-items: center;
    gap: var(--space-sm);
    padding: var(--space-sm) var(--space-md);
    border-radius: var(--radius-md);
    background: var(--color-selected);
  }
  code {
    flex: 1;
    min-width: 0;
    overflow-wrap: anywhere;
  }
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
  }
  li {
    display: flex;
    align-items: center;
    gap: var(--space-sm);
    min-height: var(--size-hit-touch);
    padding: var(--space-sm) 0;
  }
  li + li {
    border-top: var(--size-border) solid var(--color-divider);
  }
  .text {
    flex: 1;
    display: grid;
    gap: var(--space-xs);
    min-width: 0;
  }
  small {
    color: var(--color-text-secondary);
    font-size: var(--text-caption-size);
    overflow-wrap: anywhere;
  }
</style>
