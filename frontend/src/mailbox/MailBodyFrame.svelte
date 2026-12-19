<script lang="ts">
  import {onMount} from "svelte";
  let scheme=$state<"light"|"dark">("light");
  let frame=$state<HTMLIFrameElement>();
  let height=$state<number>();
  function resize(event:MessageEvent){
    if(event.origin!=="null" || !frame || event.source!==frame.contentWindow)return;
    const message=event.data;
    if(message?.type==="crayon-mail-frame-height" && Number.isSafeInteger(message.height) && message.height>0)
      height=message.height;
  }
  onMount(()=>{
    const root=document.documentElement;
    const media=matchMedia("(prefers-color-scheme: dark)");
    function sync(){
      // Each theme sets color-scheme to light or dark; without a theme the root allows both and the device decides.
      const chosen=getComputedStyle(root).colorScheme;
      scheme=chosen==="dark"||chosen==="light"?chosen:media.matches?"dark":"light";
    }
    sync();
    const observer=new MutationObserver(sync);
    observer.observe(root,{attributes:true,attributeFilter:["data-theme"]});
    media.addEventListener("change",sync);
    return ()=>{observer.disconnect();media.removeEventListener("change",sync)};
  });
  let {title, html, imageView, composer = false}: {title: string; html: string; imageView?: string; composer?: boolean} = $props();
  const assetBase=window.location.origin+"/assets/mail-frame";
  // Inline styles cannot run code or load anything under default-src 'none', so the message keeps its own layout.
  const policy="default-src 'none'; base-uri 'none'; form-action 'none'; script-src "+assetBase+"-size.js; style-src "+assetBase+".css 'unsafe-inline'";
  // A message that sets its own colors is drawn on a white page in every theme, as other mail apps do.
  const styled=$derived(!composer && /\s(style|bgcolor)=/i.test(html));
  const frameScheme=$derived(styled ? "light" : scheme);
  const documentHtml=$derived('<meta name="color-scheme" content="'+frameScheme+'"><meta http-equiv="Content-Security-Policy" content="'+policy+'"><link rel="stylesheet" href="'+assetBase+'.css"><body'+(styled?' class="styled"':'')+'><main>'+html+'</main><script src="'+assetBase+'-size.js"><'+'/script></body>');
  // Links open in a new tab outside the sandbox; the frame itself never navigates.
  const sandbox="allow-scripts allow-popups allow-popups-to-escape-sandbox";
</script>

<svelte:window onmessage={resize}/>
{#key scheme}
{#if imageView}
  <iframe bind:this={frame} style:height={height ? height+"px" : undefined} style:color-scheme={frameScheme} {title} {sandbox} referrerpolicy="no-referrer" src={imageView}></iframe>
{:else}
  <iframe bind:this={frame} style:height={height ? height+"px" : undefined} style:color-scheme={frameScheme} {title} {sandbox} referrerpolicy="no-referrer"
    srcdoc={documentHtml}></iframe>
{/if}
{/key}

<style>
  iframe {
    display: block;
    color-scheme: inherit;
    background-color: transparent;
    width: 100%;
    min-height: calc(var(--size-control) * 6);
    border: 0;
    margin-top: var(--space-xs);
  }
</style>
