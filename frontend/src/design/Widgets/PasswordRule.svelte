<script lang="ts">
  import Icon from "../DesignIcon.svelte";
  /** 비밀번호 길이 조건 한 줄. 채우면 초록 체크로 바뀐다. 입력란의 hint 자리에 둔다. */
  let { value, min = 12, text }: {
    value: string;
    /** 최소 글자 수. */
    min?: number;
    /** 조건 설명(예: "12자 이상, 다른 곳에서 쓰지 않는 비밀번호"). */
    text: string;
  } = $props();
  let length = $derived([...value].length);
</script>

<span class="PasswordRule" class:met={length >= min}>
  <Icon name={length >= min ? "check" : "circle"}/>
  {text} ({Math.min(length, 99)}/{min})
</span>

<style>
  .PasswordRule {
    display: inline-flex;
    align-items: center;
    gap: var(--space-xs);
  }
  .met {
    color: var(--color-success);
  }
</style>
