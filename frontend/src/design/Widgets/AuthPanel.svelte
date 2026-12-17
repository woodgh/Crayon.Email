<script lang="ts">
  import DesignMessage from "../DesignMessage.svelte";
  import type { Snippet } from "svelte";
  import HeadingLabel from "./HeadingLabel.svelte";
  import type { IconName } from "../DesignIcon.svelte";
  import CrayonMark from "./CrayonMark.svelte";
  import SketchCard from "./SketchCard.svelte";
  import type { Berry } from "./berryArt";
  let {
    brand,
    title,
    icon,
    description,
    notice,
    error,
    children,
  }: {
    /** 카드 위에 로고와 함께 놓는 제품 이름. 없으면 머리글 없이 카드만 둔다. */
    brand?: string;
    /** 로고로 그릴 베리(고른 색 테마). */
    berry?: Berry;
    title: string;
    icon?: IconName;
    /** 제목 아래 한 줄 안내. */
    description?: string;
    /** 알림(예: 비밀번호를 바꿔 다시 로그인해야 함). 스크린 리더에 상태로 알린다. */
    notice?: string;
    /** 실패 문구. 스크린 리더에 바로 알린다. */
    error?: string;
    /** 입력란과 단추(보통 form 하나). */
    children: Snippet;
  } = $props();
</script>

<!-- 로그인 전 화면 틀: 가운데에 로고와 제품 이름, 그 아래 제목·안내·입력을 담은 카드 하나. -->
<div class="AuthPanel">
  {#if brand}<a class="brand" href="/"><CrayonMark name={brand} size="large" /></a>{/if}
  <SketchCard tone="white">
    <div class="heading">
      <h1>{#if icon}<HeadingLabel {icon} text={title}/>{:else}{title}{/if}</h1>
      {#if description}<p>{description}</p>{/if}
    </div>
    {#if notice}<DesignMessage text={notice}/>{/if}
    {#if error}<DesignMessage error text={error}/>{/if}
    {@render children()}
  </SketchCard>
</div>

<style>
  .AuthPanel {
    display: grid;
    gap: var(--space-xl);
    width: min(100%, calc(var(--space-xxxl) * 8 + var(--space-lg)));
    margin: 0 auto;
  }
  .brand {
    justify-self: center;
    text-decoration: none;
    display: flex;
    align-items: center;
    justify-content: center;
    gap: var(--space-sm);
    min-width: 0;
    font-size: var(--text-title-size);
    line-height: var(--text-title-line);
    font-weight: var(--text-title-weight);
  }
  .heading {
    display: grid;
    gap: var(--space-xs);
  }
  h1 {
    margin: 0;
    font-size: calc(var(--text-display-size) * 1.25);
    line-height: 1.2;
    font-weight: var(--text-headline-weight);
  }
  p {
    margin: 0;
    color: var(--color-text-secondary);
    word-break: keep-all;
  }
  @media (max-width: 600px) {
    .AuthPanel {
      gap: var(--space-lg);
    }
  }
</style>
