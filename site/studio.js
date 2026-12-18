"use strict";
const $ = id => document.getElementById(id);
const bytes = data => Uint8Array.from(atob(data), c => c.charCodeAt(0));
const encode = new TextEncoder(), decode = new TextDecoder();
const templates = Object.fromEntries(examples[0].slides.map(slide => [slide.kind, slide]));
const labels = {title:"Title",subtitle:"Subtitle",image:"Image file",alt:"Image description",notes:"Speaker notes",value:"Value",detail:"Detail",unit:"Unit",takeaway:"Closing question",start:"Start",end:"End",label:"Label",highlight:"Highlight"};
let engine, slide=1, deck, filename="handoff", timer, dirty=false, ready=false, visiting=0;
function setStatus(msg,ok=false){
  $('status').textContent=msg;
  $('status').classList.toggle('error',!ok);
  for(const b of document.querySelectorAll('[data-output],#present,#restart')) b.disabled=!ok;
}
function write(data){
  const p=engine.reserve(data.byteLength);
  if(!p) throw Error('File exceeds the local size limit.');
  new Uint8Array(engine.memory.buffer,p,data.byteLength).set(data);
}
function attach(name,data){
  const n=encode.encode(name), both=new Uint8Array(n.length+data.length);
  both.set(n);both.set(data,n.length);write(both);
  if(!engine.attach(n.length)) throw Error('Could not add that image.');
}
function run(target){
  const input=encode.encode($('source').value);
  if(input.length>4000000)throw Error('Source exceeds 4 MB.');
  write(input);
  const len=engine.build(+$('syntax').selectedIndex,target,Number($('steps').value),+$('omit').checked);
  const result=new Uint8Array(engine.memory.buffer,engine.response(),Math.abs(len)).slice();
  if(len<0)throw Error(decode.decode(result));
  return result;
}
function preview(final=true,build=0){
  clearTimeout(timer);
  try{
    const html=decode.decode(run(0));
    const id=++visiting;
    // Only the editor preview reports its index. Downloaded decks are standalone.
    const bridge=';function report(){parent.postMessage({viewer:'+id+',slide,step,total:slides.length,title:slides[slide].getAttribute("aria-label")},"*")}'+
      ';const jump=go;go=(...args)=>{jump(...args);report()};'+
      'window.onmessage=e=>{if(e.source===parent&&e.data==="start")go(0,0);if(e.source===parent&&e.data==="restart")go(slide,0)};'+
      'go('+slide+','+(final?100:build)+',false);';
    const end=html.lastIndexOf('<\/script>');
    $('stage').srcdoc=html.slice(0,end)+bridge+html.slice(end);
    ready=true;
    setStatus("Preview ready",true);
  }catch(e){ready=false;setStatus(e.message+" The last valid preview stays visible.")}
}
window.onmessage=e=>{
  if(!ready||e.source!==$('stage').contentWindow||e.data?.viewer!==visiting)return;
  const d=e.data;
  if(slide!==d.slide){slide=d.slide;if(!$('form').hidden)form()}
  $('title').textContent=d.title;
  setStatus('Slide '+(slide+1)+' of '+d.total+'    /    Build '+(d.step+1)+'    /    Compiled locally',true);
};
function queue(){
  dirty=true;ready=false;clearTimeout(timer);
  timer=setTimeout(()=>preview(),330);
}
function sync(){
  $('source').value=JSON.stringify(deck,null,2);
  queue()
}
function field(parent,obj,key,label,options){
  const l=document.createElement('label');l.textContent=label||labels[key]||key;
  const t=document.createElement(options?'select':['subtitle','notes','detail'].includes(key)?'textarea':'input');
  if(options)options.forEach(v=>t.add(new Option(v,v)));
  if(t.tagName==='TEXTAREA')t.rows=key==='notes'?3:2;
  if(key==='highlight'){t.type='checkbox';t.checked=!!obj[key]}
  else{if(typeof obj[key]==='number')t.type='number';t.value=obj[key]??''}
  t.oninput=()=>{
    if(t.type==='checkbox')obj[key]=t.checked;
    else if(t.type==='number')obj[key]=t.value===''?null:Number(t.value);
    else if(!t.value&&['image','alt'].includes(key))delete obj[key];
    else obj[key]=t.value;
    if(key==='title'&&obj!==deck)$('select').options[slide].text=(slide+1)+'   '+obj.title;
    sync();
  };
  l.appendChild(t);parent.appendChild(l)
}
function group(root,name){
  const block=document.createElement('fieldset'), legend=document.createElement('legend');
  legend.textContent=name;block.appendChild(legend);root.appendChild(block);return block;
}
function form(){
  const sl=deck.slides[slide], fields=$('fields'),settings=$('settings');
  $('select').replaceChildren(...deck.slides.map((s,i)=>new Option((i+1)+'   '+s.title,i)));
  $('select').selectedIndex=slide;
  $('up').disabled=slide===0;$('down').disabled=slide===deck.slides.length-1;$('remove').disabled=deck.slides.length<2;
  settings.replaceChildren();field(settings,deck,'title','Presentation name');field(settings,deck,'theme','Theme',['marine','cobalt','plum']);
  fields.replaceChildren();field(fields,sl,'title','Slide title');
  if(sl.kind!=='statement')field(fields,sl,'subtitle');
  if(sl.kind==='cover')for(const k of ['image','alt'])field(fields,sl,k);
  if(sl.kind==='statement')for(const k of ['value','detail'])field(fields,sl,k);
  if(sl.kind==='flow'){
    sl.stages.forEach((items,i)=>{
     const box=group(fields,'Stage '+(i+1));
     items.forEach(item=>{field(box,item,'label');field(box,item,'detail')})
    });
    field(fields,sl,'takeaway');
  }
  if(sl.kind==='timeline'){
    const box=group(fields,'Time axis');
    sl.ticks.forEach((_,i)=>field(box,sl.ticks,i,'Tick '+(i+1)));
  }
  if(sl.kind==='bars')field(fields,sl,'unit');
  (sl.rows||sl.items||[]).forEach((item,i)=>{
   const box=group(fields,'Row '+(i+1));field(box,item,'label');
   const keys=sl.kind==='list'?['detail']:sl.kind==='bars'?['value']:['start','end','highlight'];
   keys.forEach(k=>field(box,item,k))
  });
  field(fields,sl,'notes')
}
function tab(raw){
  $('form').hidden=raw;$('raw').hidden=!raw;
  $('code').setAttribute('aria-pressed',String(raw));$('edit').setAttribute('aria-pressed',String(!raw));
}
function openSource(text,syntax,name,at=0,build=0){
  $('source').value=text;$('syntax').value=syntax;filename=name;slide=at;dirty=false;tab(true);
  $('edit').disabled=syntax!=='json';
  preview(false,build);
  if(ready&&syntax==='json'){deck=JSON.parse(text);tab(false);form()}
}
function load(n){
  if(dirty&&!confirm('Discard unsaved edits and load this example?'))return;
  openSource(n===2?examples[2]:JSON.stringify(examples[n],null,2),n===2?'md':'json',n===0?'handoff':'start',n===0?1:0,n===0?2:0)
}
function save(data,ext){
  const link=document.createElement('a');
  link.href=URL.createObjectURL(new Blob([data],{type:'application/octet-stream'}));link.download=filename+'.'+ext;
  link.click();setTimeout(()=>URL.revokeObjectURL(link.href),5000)
}
function move(by){
  const to=slide+by,items=deck.slides;[items[slide],items[to]]=[items[to],items[slide]];slide=to;
  form();sync()
}
function askPlayer(task){
  $('stage').contentWindow.postMessage(task,'*');$('stage').focus()
}
$('edit').onclick=()=>{
  preview();if(!ready)return;
  deck=JSON.parse($('source').value);slide=Math.min(deck.slides.length-1,slide);tab(false);form()
};
$('code').onclick=()=>tab(true);
$('syntax').onchange=()=>{$('edit').disabled=$('syntax').value!=='json';queue()};
$('select').onchange=()=>{slide=$('select').selectedIndex;form();preview()};
$('source').oninput=queue;
$('up').onclick=()=>move(-1);$('down').onclick=()=>move(1);
$('add').onclick=()=>{
  const newSlide=structuredClone(templates[$('type').value]);
  if(newSlide.kind==='cover'){delete newSlide.image;delete newSlide.alt}
  deck.slides.splice(++slide,0,newSlide);form();sync();document.querySelector('aside').scrollTop=0
};
$('remove').onclick=()=>{
  if(!confirm('Remove this slide?'))return;
  deck.slides.splice(slide,1);slide=Math.min(slide,deck.slides.length-1);form();sync()
};
$('open').onclick=()=>$('files').click();$('images').onclick=()=>$('asset').click();
$('files').onchange=async()=>{
  const f=$('files').files[0];$('files').value='';
  if(!f||(dirty&&!confirm('Discard unsaved edits and open the file?')))return;
  openSource(await f.text(),f.name.endsWith('.md')?'md':'json',f.name.replace(/\.[^.]+$/,''))
};
$('asset').onchange=async()=>{
  try{for(const f of $('asset').files)attach(f.name,new Uint8Array(await f.arrayBuffer()));preview()}
  catch(e){setStatus(e.message)}
  $('asset').value='';
};
$('save').onclick=()=>{save($('source').value,$('syntax').value);dirty=false};
for(const b of document.querySelectorAll('[data-output]'))b.onclick=()=>{
  const i=Number(b.dataset.output);
  try{save(run(i),['html','pptx','pdf'][i])}catch(e){setStatus(e.message)}
};
$('restart').onclick=()=>askPlayer('restart');
$('present').onclick=()=>{
 askPlayer('start');
 if(document.fullscreenEnabled)$('stage').requestFullscreen().catch(()=>{});
};
$('help').onclick=()=>$('guide').showModal();$('close').onclick=()=>$('guide').close();
$('example').onclick=()=>load(0);$('blank').onclick=()=>load(1);$('md').onclick=()=>load(2);
$('steps').onchange=$('omit').onchange=()=>preview();
window.addEventListener('beforeunload',e=>{if(dirty){e.preventDefault();e.returnValue=''}});
WebAssembly.instantiate(bytes(wasm),{}).then(({instance})=>{
 engine=instance.exports;
 attach('mesa.jpg',bytes(photo));load(0)
}).catch(e=>setStatus('Unable to initialize WebAssembly. '+e.message));
