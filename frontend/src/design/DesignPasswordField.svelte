<script lang="ts">
  import { tick, type Snippet } from "svelte";
  import DesignTextField from "./DesignTextField.svelte";
  import { copyText } from "../services/clipboard";
  import DesignButton from "./DesignButton.svelte";
  let {
    label,
    show,
    hide,
    copyLabel,
    copyStatus,
    value = $bindable(""),
    autocomplete,
    disabled = false,
    hint,
  }: {
    label: string;
    show: string;
    hide: string;
    copyLabel?: string;
    copyStatus?: (status: string) => void;
    value?: string;
    autocomplete: "current-password" | "new-password" | "off";
    disabled?: boolean;
    /** 입력란 아래 작은 안내 글(조건, 예시). */
    hint?: string | Snippet;
  } = $props();
  let revealed = $state(false),
    input = $state<HTMLInputElement>();
  async function toggle() {
    const start = input?.selectionStart,
      end = input?.selectionEnd;
    revealed = !revealed;
    await tick();
    input?.focus();
    if (start != null && end != null) input?.setSelectionRange(start, end);
  }
</script>

<svelte:window onblur={() => (revealed = false)} />
<DesignTextField
  {label}
  {autocomplete}
  {disabled}
  {hint}
  bind:value
  bind:input
  type={revealed ? "text" : "password"}
>
  {#snippet suffix()}
    {#if revealed && value && copyLabel}
      <DesignButton variant="plain" icon="copy" label={copyLabel} {disabled}
        onclick={async () => {
          const status = await copyText(value);
          if (status === "dnsCopyFailed") input?.select();
          copyStatus?.(status);
        }}/>
    {/if}
    <DesignButton
      variant="plain"
      onclick={toggle}
      pressed={revealed}
      label={revealed ? hide : show}
    >
      <svg
        aria-hidden="true"
        viewBox="0 0 24 24"
        fill="none"
        stroke="currentColor"
      >
        <path d="M2 12s4-7 10-7 10 7 10 7-4 7-10 7S2 12 2 12Z" /><circle
          cx="12"
          cy="12"
          r="3"
        />{#if revealed}<path d="m3 3 18 18" />{/if}
      </svg>
    </DesignButton>{/snippet}
</DesignTextField>

<style>
  svg {
    width: var(--size-icon-large);
    height: var(--size-icon-large);
    stroke-width: var(--size-focus-ring);
    display: block;
  }
</style>
