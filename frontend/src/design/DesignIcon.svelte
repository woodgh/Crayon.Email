<script module lang="ts">
  /** 프로젝트 아이콘 세트. 24×24 격자, 선 굵기 1.75로 통일한다. */
  const paths = {
    home: "M3 11l9-8 9 8M5 10v11h5v-7h4v7h5V10",
    briefcase: "M3 7h18v14H3zM8 7V4h8v3M3 12q9 5 18 0M12 13v3",
    star: "m12 2 3 6.3 7 .9-5.1 5 1.2 7-6.1-3.4-6.1 3.4 1.2-7-5.1-5 7-.9z",
    heart: "M12 21 4 13C-2 6 7 0 12 7c5-7 14-1 8 6z",
    calendar: "M3 5h18v16H3zM7 3v4m10-4v4M3 10h18",
    book: "M12 6Q7 3 2 5v14q5-2 10 1 5-3 10-1V5q-5-2-10 1v14",
    music: "M9 17V5l11-2v12M9 9l11-2M9 17a3 3 0 1 1-6 0 3 3 0 0 1 6 0M20 15a3 3 0 1 1-6 0 3 3 0 0 1 6 0",
    camera: "M3 7h4l2-3h6l2 3h4v13H3zM16 13a4 4 0 1 1-8 0 4 4 0 0 1 8 0",
    apple: "M16.5 2c.1 2.2-1.7 4.2-3.9 4.3C12.4 4.3 14.4 2.2 16.5 2ZM20.4 16.7c-.5 1.4-2 4.9-3.9 5-1.1.1-1.6-.7-3.1-.7s-2.2.8-3.3.7C7.8 21.5 5 16.7 5 12.4c0-3.5 2.2-5.7 4.8-5.7 1.4 0 2.3.8 3.5.8s2.3-1 3.9-.9c1.4.1 2.5.7 3.3 1.8-3.2 1.9-3.3 6.3-.1 8.3Z",
    google: "",
    github: "M9 21v-3c-4 1-4-2-6-2m12 5v-3c0-1-.3-1.7-1-2 3-.4 6-1.5 6-6a5 5 0 0 0-1.3-3.4 4.5 4.5 0 0 0-.1-3.6s-1.3-.4-3.9 1.3a13 13 0 0 0-6.4 0C5.7 2.6 4.4 3 4.4 3a4.5 4.5 0 0 0-.1 3.6A5 5 0 0 0 3 10c0 4.5 3 5.6 6 6-.6.4-1 1-1 2",
    warning: "M12 3 22 21H2zM12 9v5M12 17v.25",
    wand: "M3 18l11-11 3 3L6 21zM11 10l3 3M6 3v4M4 5h4M19 2v4M17 4h4M20 13v4M18 15h4",
    overview: "M3 3h7v9H3zM14 3h7v5h-7zM14 12h7v9h-7zM3 16h7v5H3z",
    applications: "M3 3h7v7H3zM14 3h7v7h-7zM3 14h7v7H3zM14 14h7v7h-7z",
    eyedropper: "m14 6 3-3a2 2 0 0 1 3 3l-3 3M12 4l8 8M13 7l4 4-9 9H4v-4z",
    sun: "M16 12a4 4 0 1 1-8 0a4 4 0 1 1 8 0M12 2v2m0 16v2M2 12h2m16 0h2M5 5l1.5 1.5m11 11L19 19M5 19l1.5-1.5m11-11L19 5",
    moon: "M20.5 14.5A9 9 0 0 1 9.5 3.5a9 9 0 1 0 11 11Z",
    appearance: "M12 3a9 9 0 1 0 0 18a9 9 0 0 0 0-18M12 3v18M15 5v14M18 8v8",
    domains: "M12 2a10 10 0 1 0 0 20a10 10 0 1 0 0-20M2 12h20M12 2a15 15 0 0 1 0 20M12 2a15 15 0 0 0 0 20",
    queue: "M3 3v18h18M7 15l4-4 3 3 5-6",
    audit: "M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8zM14 2v6h6M8 13h8M8 17h5",
    yardMailbox: "M3 17v-6a4 4 0 0 1 4-4h10a4 4 0 0 1 4 4v6H3zM13 17v-6a4 4 0 0 1 4-4M16 12h2M8 12V1.5L3 3.25 8 5M9 17v5h3v-5",
    mailbox: "M4 6h16v12H4zM4 7l8 6 8-6",
    security: "M12 22s8-4 8-10V5l-8-3-8 3v7c0 6 8 10 8 10",
    rules: "M4 21v-7M4 10V3M12 21v-9M12 8V3M20 21v-5M20 12V3M1 14h6M9 8h6M17 16h6",
    signIn: "M14 3h5a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2h-5M3 12h12M10 7l5 5-5 5",
    signOut: "M9 21H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h4M16 17l5-5-5-5M21 12H9",
    backups: "M3 4h18v5H3zM5 9v10a1 1 0 0 0 1 1h12a1 1 0 0 0 1-1V9M10 13h4",
    chevronDown: "M6 9l6 6 6-6",
    chevronLeft: "M15 18l-6-6 6-6",
    chevronRight: "M9 18l6-6-6-6",
    check: "M20 6L9 17l-5-5",
    tag: "M3 3h8l10 10-8 8L3 11zM7 7h.01",
    plus: "M12 5v14M5 12h14",
    circle: "M12 3a9 9 0 1 0 0 18a9 9 0 1 0 0-18",
    contacts: "M5 3h15v18H5zM3 7h4M3 12h4M3 17h4M15 9a2 2 0 1 1-4 0 2 2 0 1 1 4 0M9 17a4 4 0 0 1 8 0",
    accounts: "M16 21v-2a4 4 0 0 0-4-4H6a4 4 0 0 0-4 4v2M9 3a4 4 0 1 0 0 8a4 4 0 1 0 0-8M22 21v-2a4 4 0 0 0-3-3.87M16 3.13a4 4 0 0 1 0 7.75",
    pause: "M8 5v14M16 5v14",
    play: "M7 4l13 8-13 8z",
    limits: "M12 14l4-4M3.34 19a10 10 0 1 1 17.32 0",
    admins: "M15 7a3 3 0 1 0 0 0.01M10.5 11.5L3 19v2h3v-2h2v-2h2l1.5-1.5M15 4a4 4 0 1 1 0 8a4 4 0 1 1 0-8",
    aliases: "M12 8a4 4 0 1 0 0 8a4 4 0 1 0 0-8M16 8v5a3 3 0 0 0 6 0v-1a10 10 0 1 0-3.92 7.94",
    dns: "M3 4h18v6H3zM3 14h18v6H3zM7 7h.01M7 17h.01",
    more: "M5 10.75a1.25 1.25 0 1 0 0 2.5a1.25 1.25 0 1 0 0-2.5M12 10.75a1.25 1.25 0 1 0 0 2.5a1.25 1.25 0 1 0 0-2.5M19 10.75a1.25 1.25 0 1 0 0 2.5a1.25 1.25 0 1 0 0-2.5",
    close: "M18 6L6 18M6 6l12 12",
    copy: "M8 8h12v13H8zM16 8V3H3v13h5",
    download: "M12 3v12m-5-5 5 5 5-5M4 16v5h16v-5",
    menu: "M4 7h16M4 12h16M4 17h16",
    upload: "M12 15V3m-5 5 5-5 5 5M4 16v5h16v-5",
    search: "M11 3a8 8 0 1 0 0 16a8 8 0 1 0 0-16M21 21l-4.3-4.3",
    refresh: "M21 12a9 9 0 1 1-3-6.7L21 8M21 3v5h-5",
    clock: "M12 2a10 10 0 1 0 0 20a10 10 0 1 0 0-20M12 6v6l4 2",
    list: "M8 6h13M8 12h13M8 18h13M3 6h.01M3 12h.01M3 18h.01",
    alignLeft: "M3 5h18M3 10h10M3 15h18M3 20h10",
    alignCenter: "M3 5h18M7 10h10M3 15h18M7 20h10",
    alignRight: "M3 5h18M11 10h10M3 15h18M11 20h10",
    link: "M10 13a5 5 0 0 0 7.54.54l3-3a5 5 0 0 0-7.07-7.07l-1.72 1.71M14 11a5 5 0 0 0-7.54-.54l-3 3a5 5 0 0 0 7.07 7.07l1.71-1.71",
    image: "M4 5h16a1 1 0 0 1 1 1v12a1 1 0 0 1-1 1H4a1 1 0 0 1-1-1V6a1 1 0 0 1 1-1M8.5 10a1.5 1.5 0 1 0 0-3a1.5 1.5 0 1 0 0 3M21 15l-5-5L5 19",
    compose: "M4 20l4-1 12-12-3-3L5 16zM14 7l3 3",
    reply: "M10 5l-7 6 7 6M3 11h10c5 0 8 3 8 8",
    replyAll: "M8 5l-6 6 6 6M13 5l-6 6 6 6M7 11h7c4 0 7 3 7 8",
    forward: "M14 5l7 6-7 6M21 11H11c-5 0-8 3-8 8",
    archive: "M21 8v12H3V8M2 4h20v4H2zM10 12h4",
    moveTo: "M3 6h6l2 2h10v11H3zM9 14h7M13 11l3 3-3 3",
    trash: "M3 6h18M9 6V3h6v3M6 6l1 15h10l1-15M10 10v7M14 10v7",
    send: "M22 2L11 13M22 2l-7 20-4-9-9-4z",
    connections: "M9 3h6v5H9zM3 16h6v5H3zM15 16h6v5h-6zM12 8v4M6 16v-4h12v4",
    sidebar: "M5 4h14a2 2 0 0 1 2 2v12a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V6a2 2 0 0 1 2-2M9 4v16",
    settings: "M12 9a3 3 0 1 0 0 6a3 3 0 1 0 0-6M19.4 15a1.7 1.7 0 0 0 .3 1.8l.1.1a2 2 0 1 1-2.8 2.8l-.1-.1a1.7 1.7 0 0 0-1.8-.3a1.7 1.7 0 0 0-1 1.5V21a2 2 0 1 1-4 0v-.1a1.7 1.7 0 0 0-1.1-1.5a1.7 1.7 0 0 0-1.8.3l-.1.1a2 2 0 1 1-2.8-2.8l.1-.1a1.7 1.7 0 0 0 .3-1.8a1.7 1.7 0 0 0-1.5-1H3a2 2 0 1 1 0-4h.1a1.7 1.7 0 0 0 1.5-1.1a1.7 1.7 0 0 0-.3-1.8l-.1-.1a2 2 0 1 1 2.8-2.8l.1.1a1.7 1.7 0 0 0 1.8.3H9a1.7 1.7 0 0 0 1-1.5V3a2 2 0 1 1 4 0v.1a1.7 1.7 0 0 0 1 1.5a1.7 1.7 0 0 0 1.8-.3l.1-.1a2 2 0 1 1 2.8 2.8l-.1.1a1.7 1.7 0 0 0-.3 1.8V9a1.7 1.7 0 0 0 1.5 1H21a2 2 0 1 1 0 4h-.1a1.7 1.7 0 0 0-1.5 1z",
    monitor: "M4 3h16a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2M8 21h8M12 17v4",
  } as const;
  export type IconName = keyof typeof paths;
</script>

<script lang="ts">
  let { name, large = false }: { name: IconName; large?: boolean } = $props();
</script>

<svg data-icon={name} class="DesignIcon" class:large viewBox="0 0 24 24" aria-hidden="true">
  {#if name === "google"}
    <g stroke="none">
      <path fill="#4285F4" d="M21.8 12.2c0-.7-.1-1.4-.2-2.1H12v4h5.5a4.7 4.7 0 0 1-2 3.1v2.6h3.3c1.9-1.8 3-4.4 3-7.6Z"/>
      <path fill="#34A853" d="M12 22c2.7 0 5-.9 6.8-2.5l-3.3-2.6c-.9.6-2 .9-3.5.9-2.6 0-4.8-1.7-5.6-4.1H3v2.7A10 10 0 0 0 12 22Z"/>
      <path fill="#FBBC05" d="M6.4 13.7a6 6 0 0 1 0-3.4V7.6H3a10 10 0 0 0 0 8.8Z"/>
      <path fill="#EA4335" d="M12 6.2c1.5 0 2.8.5 3.8 1.5l2.9-2.9A9.6 9.6 0 0 0 12 2a10 10 0 0 0-9 5.6l3.4 2.7A5.9 5.9 0 0 1 12 6.2Z"/>
    </g>
  {:else if name === "apple"}<path fill="currentColor" stroke="none" d={paths.apple}/>{:else}<path d={paths[name]} />{/if}
</svg>

<style>
  .DesignIcon {
    flex: none;
    width: var(--size-icon);
    height: var(--size-icon);
    fill: none;
    stroke: currentColor;
    stroke-width: 1.75;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
  .DesignIcon[data-icon="yardMailbox"] { stroke-width: 1.25; }
  .large {
    width: var(--size-icon-large);
    height: var(--size-icon-large);
  }
</style>
