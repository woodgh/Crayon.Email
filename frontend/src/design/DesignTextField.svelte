<script lang="ts">
  import "./input-control.css";
  import type { Snippet } from "svelte";
  import Icon, { type IconName } from "./DesignIcon.svelte";
  let {
    label,
    value = $bindable(""),
    type = "text",
    autocomplete = "off",
    inputmode,
    prefix,
    suffix,
    suffixText,
    input = $bindable(),
    disabled = false,
    required=true,
    readOnly = false,
    placeholder,
    leadingIcon,
    hideLabel = false,
    compact = false,
    hint,
  }: {
    label: string;
    value?: string;
    type?: string;
    autocomplete?: "off" | "email" | "username" | "current-password" | "new-password" | "one-time-code";
    inputmode?: "numeric" | "text";
    prefix?: Snippet;
    suffix?: Snippet;
    suffixText?: string;
    input?: HTMLInputElement;
    disabled?: boolean;
    required?: boolean;
    readOnly?: boolean;
    /** 비어 있을 때 보이는 안내 글. 이름표를 대신하지 않는다. */
    placeholder?: string;
    /** 왼쪽 끝 장식 아이콘(검색 등). */
    leadingIcon?: IconName;
    /** 이름표를 화면에서 숨기고 스크린 리더 이름으로만 남긴다. 아이콘·안내 글로 뜻이 드러날 때만 쓴다. */
    hideLabel?: boolean;
    compact?: boolean;
    /** 입력란 아래 작은 안내 글(조건, 예시). 스크린 리더는 입력란 설명으로 읽는다. */
    hint?: string | Snippet;
  } = $props();
  const id = $props.id();
</script>

<div class="field" class:compact>
  <label for={id} class:hidden={hideLabel}>{label}</label>
  <div class="control input-control">
    {#if prefix}{@render prefix()}{:else if leadingIcon}<span class="lead"><Icon name={leadingIcon} /></span>{/if}
    <input
      {id}
      {type}
      {autocomplete}
      {inputmode}
      {disabled}
      bind:this={input}
      bind:value
      {required}
      readonly={readOnly}
      {placeholder}
      aria-describedby={[suffixText && id + "-suffix", hint && id + "-hint"].filter(Boolean).join(" ") || undefined}
      autocapitalize="none"
      spellcheck="false"
    />
    {#if suffixText}<span class="suffix-text" id={id + "-suffix"} title={suffixText}>{suffixText}</span>{/if}
    {#if suffix}{@render suffix()}{/if}
  </div>
  {#if hint}<span class="hint" id={id + "-hint"}>{#if typeof hint === "string"}{hint}{:else}{@render hint()}{/if}</span>{/if}
</div>

<style>
  .field {
    display: grid;
    gap: var(--space-sm);
    min-width: 0;
  }
  label {
    font-weight: var(--text-body-bold-weight);
  }
  .hint {
    margin-top: calc(var(--space-xs) * -1);
    color: var(--color-text-secondary);
    font-size: var(--text-caption-size);
    line-height: var(--text-caption-line);
    word-break: keep-all;
  }
  input {
    flex: 1;
    min-width: 0;
    width: 100%;
    height: var(--nested-control-height);
    padding-block: 0;
    font: inherit;
    color: var(--color-text);
    background: transparent;
    border: 0;
  }
  input:focus-visible {
    outline: 0;
  }
  input::placeholder {
    color: var(--color-text-secondary);
  }
  .suffix-text {
    flex: 0 1 auto;
    margin-inline-start: auto;
    text-align: end;
    max-width: 60%;
    overflow-wrap: anywhere;
    color: var(--color-text-secondary);
  }
  .lead {
    display: grid;
    color: var(--color-text-secondary);
  }
  .hidden {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip-path: inset(50%);
    white-space: nowrap;
  }
  /* iOS Safari는 16px보다 작은 입력란에 초점이 가면 화면을 확대한다. 터치 기기에서만 키운다. */
  @media (any-pointer: coarse), (max-width: 600px) {
    input {
      font-size: var(--text-input-touch-size);
      line-height: var(--text-input-touch-line);
    }
  }
</style>
