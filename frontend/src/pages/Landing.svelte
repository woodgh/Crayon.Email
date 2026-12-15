<script lang="ts">
  import Button from "../design/DesignButton.svelte";
  import Icon from "../design/DesignIcon.svelte";

  let { t, login, signup }: {
    t: (key: string) => string;
    login: () => void;
    signup: () => void;
  } = $props();
</script>

<div class="landing">
  <header>
    <strong class="brand"><img src="/assets/crayon-180.png" alt="" />Crayon Email</strong>
    <Button variant="plain" onclick={login}>{t("signIn")}</Button>
  </header>
  <section class="hero">
    <div>
      <h1>{t("landingTitle")}</h1>
      <p>{t("landingDescription")}</p>
      <Button size="large" onclick={signup}>{t("signupLink")} <Icon name="chevronRight" /></Button>
    </div>
  </section>
  <section class="pricing" aria-labelledby="plan-title">
    <h2 id="plan-title"><Icon name="overview" />{t("landingPlans")}</h2>
    <table aria-labelledby="plan-title">
      <thead><tr><td></td><th scope="col">{t("landingFree")}<strong>$0</strong></th><th scope="col">{t("landingPaid")}<strong>$2.99</strong></th></tr></thead>
      <tbody>
        {#each ["landingWeb", "landingNoAds", "landingClients"] as feature}
          <tr><th scope="row">{t(feature)}</th>
            {#each [feature === "landingWeb", true] as supported}
              <td>{#if supported}<span role="img" aria-label={t("landingIncluded")}><Icon name="check" /></span>{:else}<span aria-label={t("landingExcluded")} role="img">—</span>{/if}</td>
            {/each}
          </tr>
        {/each}
      </tbody>
    </table>
  </section>
</div>

<style>
  .landing {
    width: 100%;
    max-width: none;
    padding-block: var(--space-lg) var(--space-xxl);
    color: var(--color-text);
    --button-primary-background: var(--color-text);
    --button-primary-foreground: var(--color-background);
  }
  header, .brand, h2 { display: flex; align-items: center; }
  header {
    justify-content: space-between;
    padding-bottom: var(--space-md);
    border-bottom: var(--size-border) solid var(--color-divider);
  }
  .brand { gap: var(--space-sm); font-size: var(--text-callout-size); }
  .brand img {
    width: var(--space-xxl);
    padding: var(--space-xs);
    border-radius: var(--radius-sm);
    background: var(--color-stamp-paper);
  }
  .hero, .pricing {
    max-width: calc(var(--space-xxxl) * 15);
    margin-inline: auto;
  }
  .hero { padding-block: clamp(var(--space-xxl), 7vw, calc(var(--space-xxxl) * 1.5)); }
  h1, h2, p { margin: 0; word-break: keep-all; text-wrap: balance; }
  h1 {
    max-width: 19ch;
    font-family: Georgia, "AppleMyungjo", "Batang", serif;
    font-size: clamp(calc(var(--text-display-size) * 1.55), 5vw, calc(var(--text-display-size) * 2.6));
    line-height: 1.14;
    letter-spacing: -.05em;
  }
  p { margin-block: var(--space-lg) var(--space-xl); color: var(--color-text-secondary); line-height: 1.6; }
  h2 { gap: var(--space-sm); margin-bottom: var(--space-md); font-size: var(--text-headline-size); }
  table { width: 100%; border-collapse: collapse; table-layout: fixed; }
  th, td {
    border: var(--size-border) solid var(--color-divider);
    padding: var(--space-md);
    text-align: center;
    vertical-align: middle;
    overflow-wrap: anywhere;
  }
  thead { background: var(--color-surface); }
  thead th { font-size: var(--text-caption-size); color: var(--color-text-secondary); }
  thead td { width: 46%; }
  th strong { display: block; font-size: var(--text-display-size); color: var(--color-text); }
  tbody th { text-align: start; font-weight: normal; }
  td span { display: inline-flex; vertical-align: middle; }
  @media (max-width: 600px) {
    th, td { padding: var(--space-sm); }
  }
</style>
