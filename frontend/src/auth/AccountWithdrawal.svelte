<script lang="ts">
  import Button from "../design/DesignButton.svelte";
  import Password from "../design/DesignPasswordField.svelte";
  import { api } from "../services/api";

  let { login, t, busy, act, signedOut }: {
    login: string;
    t: (key: string) => string;
    busy: boolean;
    act: (fn: () => Promise<void>) => Promise<void>;
    signedOut: () => Promise<void>;
  } = $props();
  let current = $state("");
  async function withdraw() {
    await api("account", "DELETE", {current_password: current});
    current = "";
    await signedOut();
  }
</script>

<form onsubmit={event => { event.preventDefault(); if (current) void act(withdraw); }}>
  <strong>{login}</strong>
  <p>{t("withdrawHelp")}</p>
  <Password label={t("securityOld")} show={t("showPassword")} hide={t("hidePassword")}
    bind:value={current} autocomplete="current-password" disabled={busy}/>
  <div class="actions"><Button variant="danger" type="submit" disabled={busy || !current}>{t("withdrawAccount")}</Button></div>
</form>

<style>
  p { margin: 0; }
  .actions { justify-content: flex-end; }
</style>
