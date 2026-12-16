<script lang="ts">
  import AdSenseFrame from "../design/Widgets/AdSenseFrame.svelte";
  import type { Snippet } from "svelte";
  import Button from "../design/DesignButton.svelte";
  import CrayonMark from "../design/Widgets/CrayonMark.svelte";
  import Icon from "../design/DesignIcon.svelte";
  import { legalPaths } from "./legal";

  let { t, login, signup, headerPreferences }: {
    headerPreferences: Snippet;
    t: (key: string) => string;
    login: () => void;
    signup: () => void;
  } = $props();

  let menuOpen = $state(false);

  const sections = [
    { id: "landing-connect", key: "landingNavConnect" },
    { id: "landing-forward", key: "landingNavForward" },
    { id: "landing-spec", key: "landingNavSpec" },
    { id: "landing-pricing", key: "landingNavPricing" },
  ];
  // 요금 비교표. "check"는 포함, "none"은 빠짐, 그 밖의 값은 그대로 보이거나 번역 키다.
  const plans = [
    { name: "landingPlanFreeName", price: "$0", recommended: false },
    { name: "landingPlanProName", price: "$2.99", recommended: true },
  ];
  const planRows = [
    { label: "landingPlanWebmail", values: ["check", "check"] },
    { label: "landingPlanApps", values: ["none", "check"] },
    { label: "landingPlanStorage", values: ["1GB", "5GB"] },
    { label: "landingPlanDomains", values: ["landingPlanUnlimited", "landingPlanUnlimited"] },
    { label: "landingPlanAccounts", values: ["landingPlanUnlimited", "landingPlanUnlimited"] },
    { label: "landingPlanAds", values: ["landingPlanAdsShown", "landingPlanAdsNone"] },
  ];
  const specs = [
    { tag: "landingSpecReceiveTag", title: "MX → mail.crayon.email", text: "landingSpecReceiveText" },
    { tag: "landingSpecSendTag", title: "landingSpecSendTitle", text: "RSA + Ed25519 · SPF · DMARC" },
    { tag: "landingSpecAppsTag", title: "IMAP 993 · SMTP 465", text: "landingSpecAppsText" },
  ];
  const records = [
    { kind: "NS", label: "landingMockNs", done: true },
    { kind: "MX", label: "@ → mail.crayon.email", done: true },
    { kind: "TXT", label: "landingMockOwner", done: true },
    { kind: "DKIM", label: "landingMockDkim", done: false },
  ];
  const log = [
    { time: "00:00", key: "landingLog1", tone: "" },
    { time: "00:02", key: "landingLog2", tone: "" },
    { time: "00:05", key: "landingLog3", tone: "" },
    { time: "00:06", key: "landingLog4", tone: "info" },
    { time: "00:06", key: "landingLog5", tone: "info" },
    { time: "00:41", key: "landingLog6", tone: "ok" },
    { time: "01:12", key: "landingLog7", tone: "ok" },
  ];
  // 연결 방법 두 가지. DNS 업체가 Domain Connect를 지원하면 자동, 아니면 직접 넣는다.
  const paths = [
    {
      tag: "landingPathAutoTag", name: "landingPathAutoName", who: "landingPathAutoWho", recommended: true,
      steps: ["landingPathStepRegister", "landingPathAutoStep2", "landingPathAutoStep3"],
      code: [], note: "landingPathAutoNote",
    },
    {
      tag: "landingPathManualTag", name: "landingPathManualName", who: "landingPathManualWho", recommended: false,
      steps: ["landingPathStepRegister", "landingPathManualStep2", "landingPathManualStep3", "landingPathManualSend"],
      code: ["MX   @               10 mail.crayon.email.", "TXT  _crayon-verify  crayon-verification=…"], note: "",
    },
  ];
  const route = [
    { tag: "landingFromTag", title: "landingFromTitle", text: "landingFromText", relay: false },
    { tag: "product", title: "landingRelayTitle", text: "landingRelayText", relay: true },
    { tag: "landingToTag", title: "landingToTitle", text: "landingToText", relay: false },
  ];
  // 키가 아닌 값(주소·규격)은 그대로 보여 준다.
  const text = (value: string) => (value.startsWith("landing") || value === "product" ? t(value) : value);
  // 첫 화면 뒤 무늬. 글자로 그린 장식이라 스크린 리더는 건너뛴다.
  const glyphRows = Array.from({ length: 24 }, (_, row) =>
    (row % 2 ? ". . ~ . . . " : "+ . . . + . ").repeat(20));

  function scrollTo(id: string) {
    menuOpen = false;
    document.getElementById(id)?.scrollIntoView({ behavior: "smooth", block: "start" });
  }
</script>

<div class="landing">
  <div class="notice">
    <span class="pill mono">{t("landingNoticeTag")}</span>
    <span class="notice-text">{t("landingNotice")}</span>
    <Button variant="plain" size="small" onclick={() => scrollTo("landing-forward")}>{t("landingNoticeLink")} →</Button>
  </div>

  <header class="bar">
    <div class="inner header">
      <CrayonMark size="large" />
      <nav class="links" aria-label={t("landingMenu")}>
        {#each sections as section}
          <Button variant="plain" onclick={() => scrollTo(section.id)}>{t(section.key)}</Button>
        {/each}
      </nav>
      <div class="account">
        <div class="header-preferences">{@render headerPreferences()}</div>
        <Button variant="plain" onclick={login}>{t("signIn")}</Button>
        <span class="wide-only"><Button variant="landingInk" onclick={signup}>{t("landingGetStarted")}</Button></span>
        <span class="compact-only"><Button variant="plain" icon="menu" label={t("landingMenu")} expanded={menuOpen} onclick={() => (menuOpen = !menuOpen)} /></span>
      </div>
    </div>
    {#if menuOpen}
      <nav class="sheet" aria-label={t("landingMenu")}>
        {#each sections as section}
          <Button variant="plain" width="fill" onclick={() => scrollTo(section.id)}>{t(section.key)}</Button>
        {/each}
        <Button variant="landingInk" size="large" width="fill" onclick={signup}>{t("landingGetStarted")}</Button>
      </nav>
    {/if}
  </header>

  <section class="hero">
    <div class="glyph" aria-hidden="true">{#each glyphRows as row}<span>{row}</span>{/each}</div>
    <div class="inner hero-copy">
      <h1 class="masked">{t("landingHeroTitle")}</h1>
      <p class="lead masked">{t("landingLead")}</p>
      <div class="actions masked">
        <Button variant="landingAccent" size="large" onclick={signup}>{t("landingStart")}</Button>
        <Button variant="landingOutline" size="large" onclick={() => scrollTo("landing-connect")}>{t("landingSeeHow")}</Button>
      </div>
      <img class="shot" src="/assets/landing-hero.png" width="2808" height="1552" alt={t("landingHeroShotAlt")} />
    </div>
  </section>

  <section id="landing-spec" class="inner specs" aria-label={t("landingNavSpec")}>
    {#each specs as spec}
      <div class="spec">
        <span class="mono label">{t(spec.tag)}</span>
        <strong>{text(spec.title)}</strong>
        <span class="muted">{text(spec.text)}</span>
      </div>
    {/each}
  </section>

  <section id="landing-connect" class="band panel">
    <div class="inner stack">
      <div class="section-head">
        <div class="heading">
          <span class="mono fig">{t("landingFig1")}</span>
          <h2>{t("landingConnectTitle1")}<br />{t("landingConnectTitle2")}</h2>
        </div>
        <p class="muted body">{t("landingConnectLead")}</p>
      </div>

      <div class="paths">
        {#each paths as path}
          <div class="path" class:recommended={path.recommended}>
            <span class="mono label" class:accent={path.recommended}>{t(path.tag)}</span>
            <strong>{t(path.name)}</strong>
            <span class="muted who">{t(path.who)}</span>
            <ol class="steps">
              {#each path.steps as step, index}
                <li><span class="mono step-number" aria-hidden="true">{index + 1}</span><span>{t(step)}</span></li>
              {/each}
            </ol>
            {#if path.code.length}
              <pre class="mono code">{path.code.join("\n")}</pre>
            {/if}
            {#if path.note}<span class="muted note-line">{t(path.note)}</span>{/if}
          </div>
        {/each}
      </div>

      <figure class="window" aria-label={t("landingMockLabel")}>
        <div class="window-bar" aria-hidden="true">
          <span class="dot"></span><span class="dot"></span><span class="dot"></span>
          <span class="mono tab current">{t("landingMockTab")}</span>
          <span class="mono tab">{t("folderInbox")}</span>
        </div>
        <div class="window-body" aria-hidden="true">
          <div class="records">
            <div class="records-head"><strong>{t("landingMockDomain")}</strong><span class="mono chip ok">{t("landingMockReady")}</span></div>
            {#each records as record}
              <div class="record">
                <span class="mono kind">{record.kind}</span>
                <span class="record-label">{text(record.label)}</span>
                <span class="mono state" class:ok={record.done} class:pending={!record.done}>{t(record.done ? "landingMockDone" : "landingMockPending")}</span>
              </div>
            {/each}
            <span class="fake-button">{t("landingMockApprove")}</span>
          </div>
          <div class="log mono">
            {#each log as line}
              <div><span class="time">{line.time}</span><span class={line.tone}>{t(line.key)}</span></div>
            {/each}
          </div>
        </div>
      </figure>

    </div>
  </section>

  <div class="divider mono" aria-hidden="true">{"+ ".repeat(64)}</div>

  <section id="landing-forward" class="band">
    <div class="inner stack">
      <div class="heading">
        <span class="mono fig">{t("landingFig2")}</span>
        <h2>{t("landingForwardTitle1")}<br />{t("landingForwardTitle2")}</h2>
      </div>
      <ol class="route">
        {#each route as step}
          <li class:relay={step.relay}>
            <span class="mono label" class:accent={step.relay}>{t(step.tag)}</span>
            <strong>{t(step.title)}</strong>
            <span class="muted">{t(step.text)}</span>
          </li>
        {/each}
      </ol>
    </div>
  </section>

  <section id="landing-pricing" class="band panel">
    <div class="inner stack">
      <div class="section-head">
        <div class="heading">
          <span class="mono fig">{t("landingFig3")}</span>
          <h2>{t("landingPricingTitle1")}<br />{t("landingPricingTitle2")}</h2>
        </div>
        <p class="muted body">{t("landingPricingLead")}</p>
      </div>
      <div class="compare-wrap">
        <table class="compare">
          <caption class="sr-only">{t("landingNavPricing")}</caption>
          <colgroup><col class="feature-col" /><col /><col /></colgroup>
          <thead>
            <tr>
              <td></td>
              {#each plans as plan}
                <th scope="col" class:recommended={plan.recommended}>
                  <span class="mono label" class:accent={plan.recommended}>{t(plan.name)}</span>
                  <span class="price"><strong>{plan.price}</strong><span class="muted">{t("landingPlanPerMonth")}</span></span>
                </th>
              {/each}
            </tr>
          </thead>
          <tbody>
            {#each planRows as row}
              <tr>
                <th scope="row">{t(row.label)}</th>
                {#each row.values as value, index}
                  <td class:recommended={plans[index].recommended}>
                    {#if value === "check"}<Icon name="check" /><span class="sr-only">{t("landingPlanIncluded")}</span>
                    {:else if value === "none"}<span class="muted" aria-hidden="true">—</span><span class="sr-only">{t("landingPlanNotIncluded")}</span>
                    {:else}{text(value)}{/if}
                  </td>
                {/each}
              </tr>
            {/each}
          </tbody>
        </table>
      </div>
    </div>
  </section>

  <section class="band closing">
    <div class="inner closing-copy">
      <h2 class="closing-title">{t("landingClosingTitle")}</h2>
      <p class="muted body">{t("landingClosingText")}</p>
      <Button variant="landingAccent" size="large" onclick={signup}>{t("landingStart")}</Button>
    </div>
  </section>

  <AdSenseFrame label={t("advertisement")}/>

  <footer class="panel">
    <div class="inner footer">
      <div class="columns">
        <div class="column">
          <span class="mono label">{t("landingFooterProduct")}</span>
          {#each sections as section}
            <Button variant="plain" onclick={() => scrollTo(section.id)}>{t(section.key)}</Button>
          {/each}
        </div>
        <div class="column">
          <span class="mono label">{t("landingFooterLegal")}</span>
          <a class="footer-link" href={legalPaths.privacy}>{t("legalPrivacy")}</a>
          <a class="footer-link" href={legalPaths.terms}>{t("legalTerms")}</a>
          <a class="footer-link" href={legalPaths.security}>{t("legalSecurity")}</a>
        </div>
        <div class="column">
          <span class="mono label">{t("landingFooterSupport")}</span>
          <a class="footer-link" href="mailto:support@crayon.email">support@crayon.email</a>
        </div>
      </div>
      <span class="mono muted host">mail.crayon.email</span>
      <div class="wordmark" aria-hidden="true">crayon.email</div>
      <span class="muted copyright">Copyright © 2026 crayon.email</span>
    </div>
  </footer>
</div>

<style>
  .landing {
    --landing-width: calc(var(--breakpoint-wide) + var(--space-xxxl) * 6.4);
    --landing-gutter: var(--space-xxxl);
    --landing-band: calc(var(--space-xxxl) * 2.4);
    width: 100%;
    background: var(--color-landing-ground);
    color: var(--color-landing-ink);
  }
  .landing :global(.DesignButton.plain) { --button-text: var(--color-landing-ink); }
  h1, h2, p, strong { margin: 0; word-break: keep-all; }
  .mono { font-family: var(--font-family-mono); }
  .muted { color: var(--color-landing-muted); }
  .inner { width: min(100%, var(--landing-width)); margin-inline: auto; padding-inline: var(--landing-gutter); box-sizing: border-box; }
  .panel { background: var(--color-landing-panel); }
  .band { border-top: 1px solid var(--color-landing-line); }
  .band > .inner { padding-block: var(--landing-band); }
  .stack { display: grid; gap: var(--space-xxxl); }
  .label { font-size: var(--text-caption-size); color: var(--color-landing-muted); }
  .label.accent, .fig { color: var(--color-landing-accent); }
  .fig { font-size: var(--text-body-size); }
  .body { font-size: var(--text-callout-size); line-height: 1.65; max-width: 40ch; }

  .notice {
    display: flex; flex-wrap: wrap; align-items: center; justify-content: center; gap: var(--space-sm);
    padding: var(--space-xs) var(--space-lg);
    border-bottom: 1px solid var(--color-landing-line);
    font-size: var(--text-body-size);
  }
  .notice :global(.DesignButton.plain) { --button-text: var(--color-landing-accent); }
  .pill {
    padding: 0 var(--space-md); border: 1px solid var(--color-landing-accent); border-radius: var(--radius-full);
    color: var(--color-landing-accent); font-size: var(--text-caption-size); line-height: var(--text-caption-line);
  }

  .header { display: flex; flex-wrap: wrap; align-items: center; gap: var(--space-xxl); padding-block: var(--space-lg); }
  .links { display: flex; flex-wrap: wrap; gap: var(--space-xs); flex: 1 1 auto; }
  .account { display: flex; align-items: center; gap: var(--space-sm); margin-inline-start: auto; }
  .header-preferences {
    display: flex; align-items: center; gap: var(--space-xs);
    --menu-highlight-background: var(--color-landing-ground);
    --menu-highlight-foreground: var(--color-landing-ink);
  }
  .header-preferences :global(.DesignMenu) {
    gap: 0;
    border: var(--size-border) solid var(--color-landing-line);
    border-radius: var(--radius-md);
    background: var(--color-landing-panel);
    color: var(--color-landing-ink);
    box-shadow: var(--menu-shadow);
  }
  .header-preferences :global([role="menuitemradio"][aria-checked="true"]) {
    background: var(--color-landing-accent-soft);
    color: var(--color-landing-accent);
    font-weight: var(--text-body-bold-weight);
  }
  .header-preferences :global(.check) { color: var(--color-landing-accent); }
  .compact-only { display: none; }
  .sheet {
    display: grid; gap: var(--space-xs); padding: var(--space-sm) var(--space-lg) var(--space-xl);
    border-top: 1px solid var(--color-landing-line); background: var(--color-landing-panel);
  }
  .sheet :global(.DesignButton.plain) { justify-content: flex-start; }

  .hero { position: relative; overflow: hidden; border-top: 1px solid var(--color-landing-line); border-bottom: 1px solid var(--color-landing-line); }
  .glyph {
    position: absolute; inset: 0; display: grid; align-content: start; padding-block: var(--space-md);
    font-family: var(--font-family-mono); font-size: var(--text-body-size); line-height: var(--space-xxl);
    letter-spacing: 0.9em; white-space: pre; color: var(--color-landing-glyph); user-select: none; overflow: hidden;
  }
  .hero-copy {
    container-type: inline-size;
    position: relative; display: flex; flex-direction: column; align-items: center; gap: var(--space-xxl); text-align: center;
    padding-block: calc(var(--space-xxxl) * 3) calc(var(--space-xxxl) * 2);
  }
  .masked { background: var(--color-landing-ground); padding: var(--space-xs) var(--space-lg); }
  h1 {
    white-space: nowrap; padding-inline: 0;
    font-size: min(var(--text-landing-hero-size), 6cqi); line-height: var(--text-landing-hero-line);
    font-weight: var(--text-landing-hero-weight); letter-spacing: -0.03em;
  }
  .lead { white-space: pre-line; max-width: 34em; font-size: var(--text-landing-lead-size); line-height: var(--text-landing-lead-line); color: var(--color-landing-muted); }
  .actions { display: flex; flex-wrap: wrap; justify-content: center; gap: var(--space-md); }
  /* 앱 화면 캡처. 둥근 모서리와 얇은 테두리로 창처럼 보이게 한다. */
  .shot {
    display: block; width: 100%; height: auto; margin-top: var(--space-xl);
    border: 1px solid var(--color-landing-line); border-radius: var(--radius-xxxl);
    box-shadow: var(--shadow-high); background: var(--color-landing-panel);
  }

  .specs { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); }
  .spec { display: grid; gap: var(--space-sm); align-content: start; padding: var(--space-xxl) var(--space-xxl) var(--space-xxl) 0; }
  .spec + .spec { border-inline-start: 1px solid var(--color-landing-line); padding-inline-start: var(--space-xxl); }
  .spec strong { font-size: var(--text-landing-spec-size); line-height: var(--text-landing-spec-line); font-weight: var(--text-landing-spec-weight); }
  .spec .muted { font-size: var(--text-body-size); }

  .section-head { display: flex; flex-wrap: wrap; justify-content: space-between; align-items: flex-end; gap: var(--space-xxl); }
  .heading { display: grid; gap: var(--space-md); }
  h2 {
    font-size: var(--text-landing-section-size); line-height: var(--text-landing-section-line);
    font-weight: var(--text-landing-section-weight); letter-spacing: -0.02em;
  }

  .window { margin: 0; border: 1px solid var(--color-landing-line); border-radius: var(--radius-xxxl); overflow: hidden; background: var(--color-landing-ground); }
  .window-bar { display: flex; align-items: center; gap: var(--space-sm); padding: var(--space-md) var(--space-lg); border-bottom: 1px solid var(--color-landing-line); background: var(--color-landing-panel); }
  .dot { width: var(--space-md); height: var(--space-md); border-radius: var(--radius-full); background: var(--color-landing-glyph); }
  .tab { padding: var(--space-xs) var(--space-md); font-size: var(--text-caption-size); color: var(--color-landing-muted); border-radius: var(--radius-sm); }
  .tab.current { margin-inline-start: var(--space-lg); color: var(--color-landing-ink); background: var(--color-landing-ground); border: 1px solid var(--color-landing-line); }
  .window-body { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); }
  .records { display: grid; gap: var(--space-lg); align-content: start; padding: var(--space-xxl); border-inline-end: 1px solid var(--color-landing-line); }
  .records-head { display: flex; justify-content: space-between; align-items: center; gap: var(--space-sm); font-size: var(--text-landing-lead-size); }
  .record {
    display: flex; align-items: center; gap: var(--space-lg); padding: var(--space-lg);
    background: var(--color-landing-panel); border: 1px solid var(--color-landing-line); border-radius: var(--radius-md);
    font-size: var(--text-body-size);
  }
  .kind { width: var(--space-xxxl); font-size: var(--text-caption-size); color: var(--color-landing-muted); }
  .record-label { flex: 1; min-width: 0; }
  .state { font-size: var(--text-caption-size); }
  .state.ok { color: var(--color-landing-ok); }
  .state.pending { color: var(--color-landing-accent); }
  .chip {
    padding: 0 var(--space-md); border: 1px solid var(--color-landing-muted); border-radius: var(--radius-full);
    font-size: var(--text-caption-size); line-height: var(--text-caption-line); color: var(--color-landing-muted); white-space: nowrap;
  }
  .chip.ok { border-color: var(--color-landing-ok-soft); background: var(--color-landing-ok-soft); color: var(--color-landing-ok); }
  .fake-button {
    justify-self: start; padding: var(--space-md) var(--space-xl); border-radius: var(--radius-sm);
    background: var(--color-landing-accent); color: var(--color-on-landing-accent); font-size: var(--text-body-size); font-weight: var(--text-body-bold-weight);
  }
  .log { padding: var(--space-xxl); background: var(--color-landing-code); color: var(--color-on-landing-code); font-size: var(--text-body-size); line-height: 2; }
  .log div { display: flex; gap: var(--space-lg); }
  .log .time { flex: none; color: var(--color-landing-code-muted); }
  .log .info { color: var(--color-landing-code-info); }
  .log .ok { color: var(--color-landing-code-ok); }

  .paths { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: var(--space-xl); }
  .path {
    display: grid; gap: var(--space-md); align-content: start; padding: var(--space-xxl);
    border: 1px solid var(--color-landing-line); border-radius: var(--radius-xxxl); background: var(--color-landing-ground);
  }
  .path.recommended { border-color: var(--color-landing-accent); }
  .path strong { font-size: var(--text-landing-card-size); line-height: var(--text-landing-card-line); }
  .who { font-size: var(--text-body-size); }
  .steps { display: grid; gap: var(--space-sm); margin: var(--space-sm) 0 0; padding: 0; list-style: none; font-size: var(--text-body-size); }
  .steps li { display: flex; align-items: baseline; gap: var(--space-md); }
  .step-number {
    flex: none; display: inline-grid; place-items: center; width: var(--space-xl); height: var(--space-xl);
    border: 1px solid var(--color-landing-muted); border-radius: var(--radius-full); font-size: var(--text-caption-size); color: var(--color-landing-muted);
  }
  .code {
    margin: 0; padding: var(--space-lg); overflow-x: auto; border-radius: var(--radius-md);
    background: var(--color-landing-code); color: var(--color-on-landing-code); font-size: var(--text-caption-size); line-height: 1.8;
  }
  .note-line, .route .muted { font-size: var(--text-body-size); line-height: 1.6; }

  .divider {
    padding-block: var(--space-md); border-top: 1px solid var(--color-landing-line); text-align: center;
    font-size: var(--text-body-size); letter-spacing: 0.6em; white-space: nowrap; overflow: hidden; color: var(--color-landing-glyph);
  }

  .route {
    display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); margin: 0; padding: 0; list-style: none;
    border: 1px solid var(--color-landing-line); border-radius: var(--radius-xxxl); overflow: hidden; background: var(--color-landing-panel);
  }
  .route li { display: grid; gap: var(--space-md); align-content: start; padding: var(--space-xxl); }
  .route li + li { border-inline-start: 1px solid var(--color-landing-line); }
  .route li.relay { background: var(--color-landing-accent-soft); }
  .route strong { font-size: var(--text-landing-lead-size); }


  .compare-wrap { overflow-x: auto; border: 1px solid var(--color-landing-line); border-radius: var(--radius-xxxl); background: var(--color-landing-ground); }
  .compare { width: 100%; table-layout: fixed; border-collapse: collapse; font-size: var(--text-callout-size); word-break: keep-all; }
  .feature-col { width: 34%; }
  .compare th, .compare td { padding: var(--space-lg) var(--space-xxl); border-bottom: 1px solid var(--color-landing-line); text-align: center; vertical-align: middle; }
  .compare tbody th { text-align: start; font-weight: var(--text-body-weight); color: var(--color-landing-ink); }
  .compare thead th { display: table-cell; padding-block: var(--space-xxl) var(--space-xl); }
  .compare thead th .label, .compare thead th .price { display: flex; justify-content: center; }
  .compare .recommended { background: var(--color-landing-accent-soft); }
  .compare :global(svg) { color: var(--color-landing-accent); vertical-align: middle; }
  .price { align-items: baseline; gap: var(--space-sm); margin-top: var(--space-sm); }
  .price strong { color: var(--color-landing-ink); font-size: var(--text-landing-section-size); line-height: var(--text-landing-section-line); font-weight: var(--text-landing-section-weight); letter-spacing: -0.03em; }
  .closing-copy { display: flex; flex-direction: column; align-items: center; gap: var(--space-xl); text-align: center; }
  .closing-title { font-size: var(--text-landing-closing-size); line-height: var(--text-landing-closing-line); font-weight: var(--text-landing-closing-weight); letter-spacing: -0.03em; }

  footer { border-top: 1px solid var(--color-landing-line); }
  .footer { display: grid; gap: var(--space-xxxl); padding-block: calc(var(--space-xxxl) * 1.6) var(--space-xxxl); }
  .columns { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: var(--space-xxl); }
  .column { display: grid; justify-items: start; align-content: start; gap: var(--space-xs); }
  .column .label { padding-bottom: var(--space-sm); }
  .column :global(.DesignButton.plain) { --button-padding-x: 0; min-width: 0; }
  .footer-link { color: var(--color-landing-ink); font-size: var(--text-body-size); line-height: var(--button-medium-height); text-decoration: none; }
  .footer-link:hover { color: var(--color-landing-accent); }
  .host, .copyright { font-size: var(--text-caption-size); }
  .wordmark {
    font-size: var(--text-landing-wordmark-size); line-height: var(--text-landing-wordmark-line); font-weight: var(--text-landing-wordmark-weight);
    letter-spacing: -0.05em; color: var(--color-landing-line); white-space: nowrap; overflow: hidden;
  }

  @media (max-width: 1023px) {
    .links { display: none; }
    .wide-only { display: none; }
    .compact-only { display: inline-flex; }
    .window-body, .paths, .route, .specs { grid-template-columns: minmax(0, 1fr); }
    .records { border-inline-end: 0; border-bottom: 1px solid var(--color-landing-line); }
    .route li + li { border-inline-start: 0; border-top: 1px solid var(--color-landing-line); }
    .spec, .spec + .spec { padding: var(--space-xl) 0; border-inline-start: 0; }
    .spec + .spec { border-top: 1px solid var(--color-landing-line); }
  }
  @media (max-width: 600px) {
    .landing { --landing-gutter: var(--space-xl); --landing-band: calc(var(--space-xxxl) * 1.6); }
    .notice { justify-content: flex-start; }
    .notice-text { display: none; }
    .header { gap: var(--space-sm); padding-block: var(--space-sm); }
    .hero-copy { padding-block: calc(var(--space-xxxl) * 1.8) calc(var(--space-xxxl) * 1.6); gap: var(--space-xl); }
    .glyph { font-size: var(--text-caption-size); line-height: var(--space-xl); }
    .shot { margin-top: var(--space-sm); border-radius: var(--radius-md); }
    h1 { font-size: min(var(--text-landing-hero-compact-size), 6cqi); line-height: var(--text-landing-hero-compact-line); }
    .lead { font-size: var(--text-callout-size); line-height: 1.6; }
    .actions { flex-direction: column; align-self: stretch; }
    .actions :global(.DesignButton) { width: 100%; }
    h2 { font-size: var(--text-landing-section-compact-size); line-height: var(--text-landing-section-compact-line); }
    .closing-title { font-size: var(--text-landing-closing-compact-size); line-height: var(--text-landing-closing-compact-line); }
    .closing-copy :global(.DesignButton) { width: 100%; }
    .stack { gap: var(--space-xxl); }
    .records, .log, .path, .route li { padding: var(--space-lg); }
    .compare th, .compare td { padding: var(--space-md) var(--space-sm); font-size: var(--text-body-size); }
    .feature-col { width: 36%; }
    .compare .price { flex-direction: column; align-items: center; gap: 0; }
    .compare .price strong { font-size: var(--text-landing-card-size); line-height: var(--text-landing-card-line); }
    .compare tbody th { padding-inline-start: var(--space-lg); }
    .price strong { font-size: var(--text-landing-section-compact-size); line-height: var(--text-landing-section-compact-line); }
    .record { gap: var(--space-md); padding: var(--space-md); }
    .tab:not(.current) { display: none; }
    .columns { grid-template-columns: repeat(2, minmax(0, 1fr)); }
    .wordmark { font-size: var(--text-landing-wordmark-compact-size); line-height: var(--text-landing-wordmark-compact-line); }
  }
  @media (prefers-reduced-motion: reduce) {
    :global(html) { scroll-behavior: auto; }
  }
</style>
