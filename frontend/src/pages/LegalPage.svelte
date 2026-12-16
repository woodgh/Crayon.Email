<script lang="ts">
  import CrayonMark from "../design/Widgets/CrayonMark.svelte";
  import { legalPaths, legalSet, type LegalDocId } from "./legal";

  let { t, lang, doc }: {
    t: (key: string) => string;
    lang: string;
    doc: LegalDocId;
  } = $props();

  const content = $derived(legalSet(lang)[doc]);
  const docs: { id: LegalDocId; key: string }[] = [
    { id: "privacy", key: "legalPrivacy" },
    { id: "terms", key: "legalTerms" },
    { id: "security", key: "legalSecurity" },
  ];
</script>

<div class="legal">
  <header class="bar">
    <div class="inner header">
      <a class="home" href="/" aria-label={t("legalBackHome")}><CrayonMark size="large" /></a>
      <nav aria-label={t("landingFooterLegal")}>
        {#each docs as item}
          <a href={legalPaths[item.id]} aria-current={item.id === doc ? "page" : undefined}>{t(item.key)}</a>
        {/each}
      </nav>
    </div>
  </header>

  <!-- 바깥 article의 전역 폭 제한을 받지 않도록 div로 둔다. -->
  <div class="inner document">
    <h1>{content.title}</h1>
    <p class="mono updated">{content.updated}</p>
    <p class="intro">{content.intro}</p>
    {#each content.sections as section}
      <section>
        <h2>{section.heading}</h2>
        {#if section.items}
          <ul>
            {#each section.items as item}<li>{item}</li>{/each}
          </ul>
        {/if}
        {#each section.paragraphs ?? [] as paragraph}<p>{paragraph}</p>{/each}
      </section>
    {/each}
    <a class="back" href="/">← {t("legalBackHome")}</a>
  </div>
</div>

<style>
  .legal {
    --legal-width: calc(var(--space-xxxl) * 18);
    min-height: 100%;
    background: var(--color-landing-ground);
    color: var(--color-landing-ink);
  }
  .inner { width: min(100%, var(--legal-width)); margin-inline: auto; padding-inline: var(--space-xxxl); box-sizing: border-box; }
  .bar { border-bottom: 1px solid var(--color-landing-line); background: var(--color-landing-panel); }
  .header { display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: var(--space-lg); padding-block: var(--space-lg); }
  .home { color: inherit; text-decoration: none; }
  nav { display: flex; flex-wrap: wrap; gap: var(--space-xl); font-size: var(--text-body-size); }
  nav a { color: var(--color-landing-muted); text-decoration: none; line-height: var(--button-medium-height); }
  nav a:hover, nav a[aria-current="page"] { color: var(--color-landing-ink); }
  nav a[aria-current="page"] { font-weight: var(--text-body-bold-weight); }
  .document { display: grid; gap: var(--space-xl); padding-block: calc(var(--space-xxxl) * 2) calc(var(--space-xxxl) * 2.4); }
  h1 { margin: 0; font-size: var(--text-landing-section-compact-size); line-height: var(--text-landing-section-compact-line); font-weight: var(--text-landing-section-compact-weight); }
  h2 { margin: 0 0 var(--space-md); font-size: var(--text-title-size); line-height: var(--text-title-line); font-weight: var(--text-title-weight); }
  p, li { margin: 0; font-size: var(--text-callout-size); line-height: 1.75; word-break: keep-all; }
  p + p { margin-top: var(--space-md); }
  .updated { font-family: var(--font-family-mono); font-size: var(--text-caption-size); color: var(--color-landing-muted); }
  .intro { color: var(--color-landing-muted); }
  section { padding-top: var(--space-xl); border-top: 1px solid var(--color-landing-line); }
  ul { display: grid; gap: var(--space-sm); margin: 0 0 var(--space-md); padding-inline-start: var(--space-xl); }
  .back { justify-self: start; color: var(--color-landing-accent); font-size: var(--text-body-size); line-height: var(--button-medium-height); }
  @media (max-width: 600px) {
    .inner { padding-inline: var(--space-xl); }
    .header { padding-block: var(--space-sm); }
    .document { padding-block: var(--space-xxxl) calc(var(--space-xxxl) * 1.6); }
  }
</style>
