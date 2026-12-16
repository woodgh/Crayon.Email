<script lang="ts">
  import Button from "../design/DesignButton.svelte";
  import Icon from "../design/DesignIcon.svelte";
  import CrayonMark from "../design/Widgets/CrayonMark.svelte";
  import SketchCard from "../design/Widgets/SketchCard.svelte";

  let { t, login, signup }: {
    t: (key: string) => string;
    login: () => void;
    signup: () => void;
  } = $props();

  const samples = [
    { from: "Jamie Park", key: "landingSample1", tone: "blue" },
    { from: "support@vendor.io", key: "landingSample2", tone: "green" },
    { from: "Minji Lee", key: "landingSample3", tone: "yellow" },
  ];
  const steps = [
    { number: 1, title: "landingStep1Title", text: "landingStep1Text", tone: "coral", tilt: "left" },
    { number: 2, title: "landingStep2Title", text: "landingStep2Text", tone: "yellow", tilt: "right" },
    { number: 3, title: "landingStep3Title", text: "landingStep3Text", tone: "green", tilt: "left" },
  ] as const;
  const plans = [
    { name: "landingFree", price: "$0", features: ["landingWeb"], start: "landingStart", strong: false },
    { name: "landingPaid", price: "$2.99", features: ["landingWeb", "landingNoAds", "landingClients"], start: "landingStartPaid", strong: true },
  ];
  const allFeatures = ["landingWeb", "landingNoAds", "landingClients"];
  function scrollTo(id: string) {
    document.getElementById(id)?.scrollIntoView({ behavior: "smooth", block: "start" });
  }
</script>

<div class="landing">
  <header>
    <CrayonMark size="large" />
    <nav aria-label={t("landingNavHow")}>
      <Button variant="plain" onclick={() => scrollTo("landing-how")}>{t("landingNavHow")}</Button>
      <Button variant="plain" onclick={() => scrollTo("landing-plans")}>{t("landingPlans")}</Button>
      <Button variant="plain" onclick={login}>{t("signIn")}</Button>
      <Button variant="secondary" onclick={signup}>{t("signUp")}</Button>
    </nav>
  </header>

  <section class="hero">
    <div class="copy">
      <span class="tag"><SketchCard tone="green" tilt="left">{t("landingTag")}</SketchCard></span>
      <h1>{t("landingTitleStart")} <span class="mark"><svg aria-hidden="true" viewBox="0 0 300 40" preserveAspectRatio="none"><path d="M6 26c40-10 90-14 140-10s100 8 148-6"/></svg><span>{t("landingTitleMark")}</span></span>{t("landingTitleEnd")}</h1>
      <p>{t("landingLead")}</p>
      <div class="actions">
        <Button size="large" onclick={signup}>{t("landingStart")}</Button>
        <Button size="large" variant="secondary" onclick={() => scrollTo("landing-plans")}>{t("landingSeePlans")}</Button>
      </div>
    </div>
    <div class="sample">
      <SketchCard tone="white" tilt="right">
        <div class="sample-head"><strong>{t("folderInbox")}</strong><span>admin@ducky.build</span></div>
        <ul>
          {#each samples as sample}
            <li>
              <span class="avatar {sample.tone}" aria-hidden="true">{sample.from[0].toUpperCase()}</span>
              <span class="mail"><strong>{sample.from}</strong><span>{t(sample.key)}</span></span>
            </li>
          {/each}
        </ul>
        <span class="connected"><Icon name="check" />{t("landingSampleConnected")}</span>
      </SketchCard>
    </div>
  </section>

  <section id="landing-how" class="band">
    <h2>{t("landingStepsTitle")}</h2>
    <ol class="steps">
      {#each steps as step}
        <li>
          <SketchCard tone={step.tone} tilt={step.tilt}>
            <span class="number {step.tone}">{step.number}</span>
            <h3>{t(step.title)}</h3>
            <p>{t(step.text)}</p>
          </SketchCard>
        </li>
      {/each}
    </ol>
  </section>

  <section id="landing-plans" class="band">
    <h2>{t("landingPlans")}</h2>
    <div class="plans">
      {#each plans as plan}
        <SketchCard tone={plan.strong ? "blue" : "white"} tilt={plan.strong ? "right" : "none"} strong={plan.strong}>
          <h3>{t(plan.name)} <span class="price">{plan.price}</span></h3>
          <ul class="features">
            {#each allFeatures as feature}
              {@const included = plan.features.includes(feature)}
              <li class:excluded={!included}>
                <span role="img" aria-label={t(included ? "landingIncluded" : "landingExcluded")}>{#if included}<Icon name="check" />{:else}–{/if}</span>
                {t(feature)}
              </li>
            {/each}
          </ul>
          <Button variant={plan.strong ? "primary" : "secondary"} width="fill" onclick={signup}>{t(plan.start)}</Button>
        </SketchCard>
      {/each}
    </div>
  </section>

  <footer>
    <span>© 2026 {t("product")}</span>
    <span>mail.crayon.email</span>
  </footer>
</div>

<style>
  .landing {
    width: 100%;
    max-width: none;
    padding-block: var(--space-lg) var(--space-xxl);
    color: var(--color-text);
  }
  header, .hero, .band, footer {
    width: min(100%, var(--breakpoint-wide));
    margin-inline: auto;
  }
  header {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-md);
  }
  nav { display: flex; flex-wrap: wrap; align-items: center; gap: var(--space-xs); }
  h1, h2, h3, p { margin: 0; word-break: keep-all; text-wrap: balance; }
  .hero {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-xxl);
    padding-block: var(--space-xxl) var(--space-xxxl);
  }
  .copy {
    flex: 1 1 calc(var(--space-xxxl) * 7);
    display: grid;
    justify-items: start;
    gap: var(--space-xl);
    min-width: 0;
  }
  .tag { --hand-radius-card: var(--hand-radius-control); font-family: var(--font-hand); font-weight: var(--text-body-bold-weight); font-size: var(--text-title-size); }
  .tag :global(.SketchCard) { padding: var(--space-xs) var(--space-lg); }
  h1 {
    font-size: clamp(calc(var(--text-display-size) * 1.4), 5vw, calc(var(--text-display-size) * 1.9));
    line-height: 1.15;
  }
  .mark { position: relative; display: inline-block; }
  .mark svg {
    position: absolute;
    inset-inline: -4%;
    bottom: 0;
    width: 108%;
    height: 50%;
    filter: url(#crayon-wax);
  }
  .mark path {
    fill: none;
    stroke: var(--color-crayon-yellow);
    stroke-width: var(--space-xl);
    stroke-linecap: round;
  }
  .mark > span { position: relative; }
  .copy > p {
    max-width: 40ch;
    font-size: var(--text-callout-size);
    line-height: 1.7;
    color: var(--color-text-secondary);
  }
  .actions { display: flex; flex-wrap: wrap; gap: var(--space-md); }
  .sample { flex: 1 1 calc(var(--space-xxxl) * 6); min-width: 0; }
  .sample-head { display: flex; flex-wrap: wrap; align-items: baseline; justify-content: space-between; gap: var(--space-sm); }
  .sample-head strong { font-family: var(--font-hand); font-size: var(--text-headline-size); }
  .sample-head span { font-size: var(--text-caption-size); color: var(--color-text-secondary); }
  .sample ul, .features, .steps { margin: 0; padding: 0; list-style: none; }
  .sample li {
    display: flex;
    align-items: center;
    gap: var(--space-md);
    padding-block: var(--space-md);
    border-bottom: var(--size-rim) dashed var(--color-border);
  }
  .avatar {
    display: inline-flex;
    flex: none;
    align-items: center;
    justify-content: center;
    width: var(--space-xxl);
    height: var(--space-xxl);
    border: var(--size-rim) solid var(--color-border-strong);
    border-radius: var(--radius-full);
    font-family: var(--font-hand);
    font-weight: var(--text-body-bold-weight);
    font-size: var(--text-title-size);
  }
  .avatar.blue { background: var(--color-crayon-blue); }
  .avatar.green { background: var(--color-crayon-green); }
  .avatar.yellow { background: var(--color-crayon-yellow); }
  .mail { display: grid; min-width: 0; }
  .mail span { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .connected {
    display: inline-flex;
    align-items: center;
    gap: var(--space-sm);
    color: var(--color-crayon-green-ink);
    font-family: var(--font-hand);
    font-weight: var(--text-body-bold-weight);
    font-size: var(--text-title-size);
  }
  .band { display: grid; gap: var(--space-xl); padding-block: var(--space-xl) var(--space-xxxl); }
  h2 { font-size: calc(var(--text-display-size) * 1.25); line-height: 1.2; }
  h3 { font-size: var(--text-headline-size); line-height: var(--text-headline-line); }
  .steps, .plans {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, calc(var(--space-xxxl) * 5)), 1fr));
    gap: var(--space-xl);
  }
  .number {
    font-family: var(--font-hand);
    font-weight: var(--text-body-bold-weight);
    font-size: calc(var(--text-display-size) * 1.4);
    line-height: 1;
  }
  .number.coral { color: var(--color-crayon-coral-ink); }
  .number.yellow { color: var(--color-crayon-yellow-ink); }
  .number.green { color: var(--color-crayon-green-ink); }
  .steps p { line-height: 1.7; }
  .price { margin-inline-start: var(--space-sm); font-size: var(--text-display-size); }
  .features { display: grid; gap: var(--space-sm); }
  .features li { display: flex; align-items: center; gap: var(--space-sm); }
  .features span { display: inline-flex; justify-content: center; width: var(--size-icon); }
  .excluded { color: var(--color-text-secondary); }
  footer {
    display: flex;
    flex-wrap: wrap;
    justify-content: space-between;
    gap: var(--space-md);
    padding-top: var(--space-xl);
    border-top: var(--size-rim) dashed var(--color-border);
    font-family: var(--font-hand);
    font-size: var(--text-title-size);
  }
  @media (prefers-reduced-motion: reduce) {
    :global(html) { scroll-behavior: auto; }
  }
</style>
