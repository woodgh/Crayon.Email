<script lang="ts">
  import NewPasswordFields from "../design/Widgets/NewPasswordFields.svelte";
  import Password from "../design/DesignPasswordField.svelte";
  import Card from "../design/DesignCard.svelte";
  import Button from "../design/DesignButton.svelte";
  import { api, ApiError } from "../services/api";
  let { t, busy, act, signedOut }: {
    t: (key: string) => string;
    busy: boolean;
    act: (fn: () => Promise<void>) => Promise<void>;
    signedOut: () => Promise<void>;
  } = $props();
  let current = $state(""),
    replacement = $state(""),
    confirmation = $state("");
  async function change() {
    if (replacement !== confirmation)
      throw new ApiError("securityMismatch", 400);
    await api("preferences/password", "PUT", {
      current_password: current,
      new_password: replacement,
    });
    current = replacement = confirmation = "";
    await signedOut();
  }
</script>

<Card borderless icon="admins" title={t("securityPassword")} subtitle={t("securityPasswordHelp")}>
  <form
    onsubmit={(e) => {
      e.preventDefault();
      void act(change);
    }}
  >
    <Password
      label={t("securityOld")}
      show={t("showPassword")}
      hide={t("hidePassword")}
      bind:value={current}
      autocomplete="current-password"
      disabled={busy}
    />
    <NewPasswordFields {t} {busy} bind:replacement bind:confirmation />
    <div class="actions end">
      <Button
        type="submit"
        disabled={busy || !current || !replacement || !confirmation}
        >{t("securityPassword")}</Button
      >
    </div>
  </form>
</Card>

<style>
  .end { justify-content: flex-end; }
</style>
