<script lang="ts">
  import DesignMessage from "./DesignMessage.svelte";
  import {onMount,tick} from "svelte";
  import Button from "./DesignButton.svelte";
  import Dropdown from "./DesignDropdownButton.svelte";
  import Field from "./DesignTextField.svelte";
  import Icon, {type IconName} from "./DesignIcon.svelte";
  let {t,initialQuote,initialHtml,initialText,disabled=false,uploadImage,text=$bindable(""),html=$bindable("")}:{
    t:(key:string)=>string;
    initialQuote?:string;
    initialHtml?:string;
    initialText?:string;
    disabled?:boolean;
    /** 이미지를 서버에 올리고 삽입할 URL을 돌려준다. */
    uploadImage?:(file:File)=>Promise<string>;
    text?:string;
    html?:string;
  }=$props();
  let editor:HTMLDivElement;
  let imagePicker=$state<HTMLInputElement>();
  let linkInput=$state<HTMLInputElement>();
  let selection:Range|undefined;
  let level=$state("p"),pressed=$state<string[]>([]);
  let linkOpen=$state(false),linkUrl=$state(""),linkError=$state("");
  let uploading=$state(false),uploadError=$state("");
  const formatCommands=[
    ["bold","formatBold","B"],["italic","formatItalic","I"],["underline","formatUnderline","U"],
    ["strikeThrough","formatStrike","S"],["insertUnorderedList","formatList","list"]
  ] as const;
  const alignmentCommands=[
    ["justifyLeft","formatLeft","alignLeft"],["justifyCenter","formatCenter","alignCenter"],["justifyRight","formatRight","alignRight"]
  ] as const;
  const commands=[...formatCommands,...alignmentCommands];
  const levels=$derived([{value:"p",name:t("paragraphStyle")},...[1,2,3,4,5].map(n=>({value:"h"+n,name:t("formatHeadingLevel").replace("{level}",String(n))}))]);
  function normalizeLink(raw:string):string|null{
    const trimmed=raw.trim();
    if(!trimmed)return null;
    const candidate=/^[a-zA-Z][a-zA-Z0-9+.-]*:/.test(trimmed)?trimmed:"https://"+trimmed;
    try{
      const parsed=new URL(candidate);
      if(parsed.protocol==="http:"||parsed.protocol==="https:"||parsed.protocol==="mailto:")return parsed.href;
    }catch{return null}
    return null;
  }
  function sanitizeInitialHtml(raw:string):DocumentFragment{
    const doc=new DOMParser().parseFromString(raw,"text/html");
    for(const bad of doc.body.querySelectorAll("script,style,iframe,object,embed,form"))bad.remove();
    for(const el of doc.body.querySelectorAll("*")){
      for(const attr of [...el.attributes]){
        if(attr.name.toLowerCase().startsWith("on"))el.removeAttribute(attr.name);
        else if((attr.name==="href"||attr.name==="src")&&/^\s*javascript:/i.test(attr.value))el.removeAttribute(attr.name);
      }
    }
    const frag=document.createDocumentFragment();
    while(doc.body.firstChild)frag.append(doc.body.firstChild);
    return frag;
  }
  onMount(()=>{
    if(initialHtml){
      editor.replaceChildren(sanitizeInitialHtml(initialHtml));
      update();
      return;
    }
    if(initialText){
      const lines=initialText.split(/\r?\n/);
      const frag=document.createDocumentFragment();
      for(const line of lines){
        const p=document.createElement("p");
        if(line)p.textContent=line;else p.append(document.createElement("br"));
        frag.append(p);
      }
      editor.replaceChildren(frag);
      update();
      return;
    }
    if(initialQuote===undefined)return;
    const first=document.createElement("p"),quote=document.createElement("blockquote");
    first.append(document.createElement("br"));
    for(const [index,line] of initialQuote.split(/\r?\n/).entries()){
      if(index)quote.append(document.createElement("br"));
      quote.append(line);
    }
    const separator=document.createElement("p");
    separator.textContent="------ Reply -----";
    editor.replaceChildren(first,separator,quote);update();
    selection=document.createRange();selection.setStart(first,0);selection.collapse(true);
  });
  function remember(){
    const sel=getSelection();
    if(!sel?.rangeCount||!editor?.contains(sel.anchorNode)||!editor.contains(sel.focusNode))return;
    selection=sel.getRangeAt(0).cloneRange();
    const tag=document.queryCommandValue("formatBlock").toLowerCase();
    level=/^h[1-5]$/.test(tag)?tag:"p";
    pressed=commands.filter(([cmd])=>document.queryCommandState(cmd)).map(([cmd])=>cmd);
  }
  function update(){
    text=editor.innerText;
    const copy=editor.cloneNode(true) as HTMLElement;
    for(const node of copy.querySelectorAll<HTMLElement>("[style]")){
      const align=node.style.textAlign;
      if(["left","center","right"].includes(align))node.setAttribute("align",align);
    }
    html=copy.innerHTML;
    remember();
  }
  function restoreSelection():Range{
    editor.focus();
    const sel=getSelection();
    if(sel&&selection&&editor.contains(selection.commonAncestorContainer)){
      sel.removeAllRanges();
      sel.addRange(selection);
      return sel.getRangeAt(0);
    }
    const range=document.createRange();
    range.selectNodeContents(editor);
    range.collapse(false);
    sel?.removeAllRanges();
    sel?.addRange(range);
    return range;
  }
  const alignments:Record<string,string>={justifyLeft:"left",justifyCenter:"center",justifyRight:"right"};
  const blocks="p,div,h1,h2,h3,h4,h5,h6,li,pre,blockquote";
  function alignSelection(sel:Selection,align:string){
    if(!sel.rangeCount)return;
    const element=(node:Node|null)=>node instanceof Element?node:node?.parentElement;
    const blockAt=(node:Node|null)=>element(node)?.closest(blocks);
    // A fresh contenteditable can contain bare text without a paragraph.
    if(blockAt(sel.anchorNode)===editor || blockAt(sel.focusNode)===editor){
      document.execCommand("formatBlock",false,"p");
    }
    const range=sel.getRangeAt(0);
    const targets=range.collapsed?[blockAt(sel.anchorNode)]:
      [...editor.querySelectorAll(blocks)].filter(block=>range.intersectsNode(block));
    for(const block of targets){
      if(block instanceof HTMLElement && block!==editor && editor.contains(block)){
        block.setAttribute("align",align);
        block.style.textAlign=align;
      }
    }
  }
  async function apply(cmd:string,value?:string){
    const saved=selection?.cloneRange();
    await tick();
    editor.focus();
    const sel=getSelection();
    if(sel&&saved&&editor.contains(saved.commonAncestorContainer)){
      sel.removeAllRanges();sel.addRange(saved);
    }
    document.execCommand("styleWithCSS",false,"false");
    if(sel && alignments[cmd])alignSelection(sel,alignments[cmd]);
    else document.execCommand(cmd,false,value);
    update();
  }
  function toggleLink(){
    linkError="";
    linkOpen=!linkOpen;
    if(linkOpen){
      const anchor=(selection?.commonAncestorContainer instanceof Element
        ? selection.commonAncestorContainer : selection?.commonAncestorContainer?.parentElement)?.closest("a");
      linkUrl=anchor?.getAttribute("href")??"";
      void tick().then(()=>linkInput?.focus());
    }
  }
  function handleLinkKey(e:KeyboardEvent){
    if(!linkOpen||!linkInput||document.activeElement!==linkInput)return;
    if(e.key==="Escape"){e.preventDefault();linkOpen=false;linkError="";}
    else if(e.key==="Enter"){e.preventDefault();void insertLink();}
  }
  async function insertLink(){
    const href=normalizeLink(linkUrl);
    if(!href){linkError=t("invalidLinkUrl");return}
    linkOpen=false;linkError="";
    await tick();
    const range=restoreSelection();
    if(range.collapsed){
      const a=document.createElement("a");
      a.href=href;a.textContent=href;a.rel="noopener noreferrer";
      range.insertNode(a);
      range.setStartAfter(a);range.collapse(true);
    }else{
      document.execCommand("createLink",false,href);
    }
    linkUrl="";
    update();
  }
  async function insertImages(files:File[]){
    if(!uploadImage||!files.length||uploading)return;
    uploading=true;uploadError="";
    try{
      for(const file of files){
        if(!file.type.startsWith("image/"))continue;
        const url=await uploadImage(file);
        await tick();
        const range=restoreSelection();
        const img=document.createElement("img");
        img.src=url;img.alt=file.name;
        range.deleteContents();
        range.insertNode(img);
        range.setStartAfter(img);range.collapse(true);
        update();
      }
    }catch{
      uploadError=t("imageUploadFailed");
    }finally{
      uploading=false;
      if(imagePicker)imagePicker.value="";
    }
  }
  function handlePaste(e:ClipboardEvent){
    const imageFiles=Array.from(e.clipboardData?.files??[]).filter(f=>f.type.startsWith("image/"));
    if(imageFiles.length && uploadImage){
      e.preventDefault();
      void insertImages(imageFiles);
      return;
    }
    e.preventDefault();
    document.execCommand("insertText",false,e.clipboardData?.getData("text/plain")??"");
  }
  function handleDrop(e:DragEvent){
    e.preventDefault();
    const imageFiles=Array.from(e.dataTransfer?.files??[]).filter(f=>f.type.startsWith("image/"));
    if(imageFiles.length && uploadImage)void insertImages(imageFiles);
  }
  function shortcut(e:InputEvent){
    if(e.isComposing||e.inputType!=="insertText"||e.data!==" ")return;
    const sel=getSelection();
    if(!sel?.rangeCount||!sel.isCollapsed)return;
    const prefix=sel.getRangeAt(0).cloneRange();
    const block=sel.anchorNode?.parentElement?.closest("p,div,h1,h2,h3,h4,h5,li");
    if(!block||!editor.contains(block))return;
    prefix.setStart(block,0);
    const mark=prefix.toString();
    if(!/^#{1,5}$/.test(mark)&&mark!=="-")return;
    e.preventDefault();sel.removeAllRanges();sel.addRange(prefix);
    if(mark==="-")document.execCommand("insertUnorderedList");
    else document.execCommand("formatBlock",false,"h"+mark.length);
    document.execCommand("delete");update();
  }
</script>
<svelte:document onselectionchange={remember} onkeydown={handleLinkKey}/>
{#snippet commandButtons(group: readonly (typeof commands[number])[])}
  {#each group as [cmd,label,mark]}
    <Button variant="plain" size="small" {disabled} label={t(label)} pressed={pressed.includes(cmd)} onmousedown={e=>e.preventDefault()} onclick={()=>apply(cmd)}>
      {#if mark.length===1}<span class={cmd}>{mark}</span>{:else}<Icon name={mark as IconName}/>{/if}
    </Button>
  {/each}
{/snippet}
<div class="tools" role="group" aria-label={t("documentFormat")}>
  <Dropdown variant="quiet" size="small" {disabled} label={t("paragraphStyleMenu")} selected={level} options={levels}
    displayValue={level==="p"?t("paragraphStyle"):level.toUpperCase()} change={v=>apply("formatBlock",v)}/>
  {@render commandButtons(formatCommands)}
  <Button variant="plain" size="small" {disabled} label={t("formatLink")} pressed={linkOpen} onmousedown={e=>e.preventDefault()} onclick={toggleLink}>
    <Icon name="link"/>
  </Button>
  {#if uploadImage}
    <input hidden type="file" accept="image/png,image/jpeg,image/gif,image/webp" bind:this={imagePicker}
      onchange={()=>void insertImages(Array.from(imagePicker?.files??[]))}/>
    <Button variant="plain" size="small" disabled={disabled||uploading} label={t("formatImage")} onmousedown={e=>e.preventDefault()} onclick={()=>imagePicker?.click()}>
      <Icon name="image"/>
    </Button>
  {/if}
  {@render commandButtons(alignmentCommands)}
</div>
{#if linkOpen}
  <div class="link-bar" role="group" aria-label={t("formatLink")}>
    <div class="link-input"><Field label={t("formatLink")} hideLabel placeholder={t("linkUrlPlaceholder")} bind:value={linkUrl} bind:input={linkInput} required={false} {disabled}/></div>
    <Button size="small" {disabled} onclick={()=>void insertLink()}>{t("insertLink")}</Button>
    <Button variant="plain" size="small" {disabled} onclick={()=>{linkOpen=false;linkError="";}}>{t("cancelEdit")}</Button>
  </div>
{/if}
{#if linkError || uploadError}<DesignMessage error text={linkError || uploadError}/>{/if}
<div class="body" bind:this={editor} contenteditable={!disabled} role="textbox" tabindex={disabled?-1:0} aria-multiline="true" aria-label={t("markdownBody")}
  data-placeholder={t("composePlaceholder")} oninput={update} onbeforeinput={shortcut}
  onpaste={handlePaste}
  ondrop={handleDrop}></div>
<style>
  .tools{display:flex;align-items:center;flex-wrap:wrap;gap:var(--space-xs);border-bottom:var(--size-border) solid var(--color-divider);padding-block:var(--space-sm)}
  .tools :global(.DesignButton > .label){display:inline-flex;align-items:center;justify-content:center}
  .tools :global(button[aria-pressed="true"]){background:var(--color-selected);color:var(--color-on-selected)}
  .tools :global(.DesignMenu){inset-inline-start:0;inset-inline-end:auto}
  .link-bar{display:flex;align-items:center;gap:var(--space-sm);padding-block:var(--space-sm);border-bottom:var(--size-border) solid var(--color-divider)}
  .link-input{flex:1;min-width:0}
  .editor-error{margin:var(--space-xs) 0 0;color:var(--color-danger);font-size:var(--text-caption-size);line-height:var(--text-caption-line)}
  .bold{font-weight:bold}.italic{font-style:italic}.underline{text-decoration:underline}.strikeThrough{text-decoration:line-through}
  .body{min-height:calc(var(--space-xxxl)*5);padding-block:var(--space-md);white-space:pre-wrap;overflow-wrap:anywhere;font-size:var(--text-callout-size);line-height:var(--text-callout-line)}
  .body:focus{outline:none}.tools:has(+ .body:focus-visible){border-color:var(--color-focus)}
  .body:empty::before{content:attr(data-placeholder);color:var(--color-text-secondary);pointer-events:none}
  .body :global(:is(p,h1,h2,h3,h4,h5,ul)){margin:0 0 var(--space-md)}
  .body :global(h1){font-size:var(--text-display-size)}.body :global(h2){font-size:var(--text-headline-size)}.body :global(h3){font-size:var(--text-title-size)}
  .body :global(a){color:var(--color-primary);text-decoration:underline}
  .body :global(img){max-width:100%;height:auto;border-radius:var(--radius-sm);display:block;margin-block:var(--space-sm)}
</style>
