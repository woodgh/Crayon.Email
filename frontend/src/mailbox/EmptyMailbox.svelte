<script lang="ts">
  import type {IconName} from "../design/DesignIcon.svelte";
  import MailHeading from "./MailHeading.svelte";
  import MailSplit from "./MailSplit.svelte";
  import "./outlook.css";

  let {t, folders, view, change}: {
    t: (key: string) => string;
    folders: {id: string; icon: IconName; text: string}[];
    view?: string;
    change: (folder: string) => void;
  } = $props();
  const options = $derived(folders.filter(item => item.id !== "mailbox:compose").map(item => ({
    value: item.id.slice("mailbox:".length), name: item.text, icon: item.icon,
  })));
  const folder = $derived(options.find(item => item.value === view) ?? options[0]);
</script>

{#if folder}
  <div class="stack mailbox-page">
    <MailSplit selected={false} label={folder.name}>
      {#snippet messageList()}
        <section class="list-pane" aria-label={folder.name}>
          <div class="list-head">
            <MailHeading title={folder.name} icon={folder.icon}
              navigation={{selected: folder.value, options, disabled: false, change}}/>
          </div>
          <p class="folder-empty">{t("emptyFolder")}</p>
        </section>
      {/snippet}
      {#snippet reader()}<section class="reading-pane" aria-label={t("message")}></section>{/snippet}
    </MailSplit>
  </div>
{/if}
