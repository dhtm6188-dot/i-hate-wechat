'use strict';
const $ = selector => document.querySelector(selector);
const dialog = $('dialog'), stage = $('#screen');
const decode = new TextDecoder();
function showError(){ $('#error').hidden = false }
async function start(){
  const binary=Uint8Array.from(atob('__WASM__'), c=>c.charCodeAt(0));
  // Reuse the demo directory across reloads in one tab, without saving any messages.
  const fresh=()=>crypto.getRandomValues(new Uint32Array(1))[0];
  const directory=Array.from({length:16},fresh);
  try{
    const name='ihw-directory-v1', previous=JSON.parse(sessionStorage.getItem(name));
    if(Array.isArray(previous)&&previous.length===16&&previous.every(Number.isInteger))directory.splice(0,16,...previous);
    else sessionStorage.setItem(name,JSON.stringify(directory));
  }catch{ /* Storage is optional. */ }
  const {instance}=await WebAssembly.instantiate(binary,{env:{number_word:i=>directory[i]??fresh()}});
  const engine=instance.exports;
  let deadline=0, timer, saved=false, savingFailed=false, pressed=false, composing=false;
  const key='ihw-desk-v1';
  /*ASSISTANT*/
  const wall=()=>Math.floor(Date.now()/1000)-new Date().getTimezoneOffset()*60;
  const write=text=>{for(const c of text) engine.input(c.codePointAt(0))};
  const read=addr=>decode.decode(new Uint8Array(engine.memory.buffer,addr,engine.size()));
  const field=()=>$('.modal-card')?$('.modal-card textarea'):$('.board-search input')||$('textarea');
  /*VAULT*/
  /*JOINGROUP*/
  function warn(text){
    const notice=document.createElement('div');
    notice.className='flash';notice.textContent=text;
    document.body.append(notice);setTimeout(()=>notice.remove(),4500);
  }
  let storageBlocked=false,baseSnapshot=null;
  function persist(action){
    if(storageBlocked)return;
    const text=read(engine.snapshot());
    try{
      if(text){
        if(new Blob([text]).size>4*1024*1024)throw Error('limit');
        if(text===baseSnapshot)return;
        if(localStorage.getItem(key)!==baseSnapshot){
          storageBlocked=true;savingFailed=true;warn('另一页面已修改本机存档。请刷新后再继续保存。');return
        }
        localStorage.setItem(key,text);baseSnapshot=text;
        saved=true;
      }else if(saved||action==='reset'||action==='save-local'){
        localStorage.removeItem(key);baseSnapshot=null;
        saved=false;
      }
      savingFailed=false;
    }catch{
      if(!savingFailed)warn('浏览器未能更新本机存档，请检查存储权限或可用空间。');
      savingFailed=true;
    }
  }
  function updateClock(){
    const t=engine.simulated_now();
    const stamp=$('.clock');
    if(stamp)stamp.lastChild.textContent=' '+[Math.floor(t/3600)%24,Math.floor(t/60)%60].map(n=>('0'+n).slice(-2)).join(':');
    const pending=$('[data-until]');
    if(pending)pending.textContent=Math.max(0,Number(pending.dataset.until)-t)+' 秒后送出 · 仅本机';
  }
  function startProduct(){
    engine.clock(wall());
    try{
      const data=localStorage.getItem(key);
      if(data){
        baseSnapshot=data;
        if(data.length>4*1024*1024)throw Error('limit');
        write(data);
        saved=!!engine.restore(wall());
        if(!saved){storageBlocked=true;warn('无法识别旧存档，已保留原件并暂停写入。')}
      }
    }catch{ /* Storage is optional. */ }
  }
  document.addEventListener('compositionstart',()=>composing=true);
  document.addEventListener('compositionend',()=>composing=false);
  document.addEventListener('pointerdown',()=>pressed=true,true);
  for(const type of ['pointerup','pointercancel','blur'])window.addEventListener(type,()=>pressed=false,true);
  window.addEventListener('pagehide',()=>{
    if(saved){write(field()?.value||'');engine.capture_draft(); persist('leave')}
  });
  setInterval(()=>{
    const due=engine.clock(wall());
    if(due&&!pressed&&!composing&&!dialog.open&&document.body.classList.contains('using'))dispatch('tick');
    updateClock();
  },220);
  function dispatch(action){
    const groupScroll=$('.group-fields')?.scrollTop;
    const limit=$('#group-limit');
    if(limit) engine.group_limit(Number.isInteger(limit.valueAsNumber)&&limit.valueAsNumber>=2&&limit.valueAsNumber<=12?limit.valueAsNumber:0);
    const last=field();
    const caret=last&&document.activeElement===last?[last.selectionStart,last.selectionEnd]:null;
    const scroll=$('.log')?.scrollTop;
    const pageTop=$('.sheet-page')?.scrollTop;
    const listTop=$('.threads')?.scrollTop;
    const draft=last?.value||'';
    engine.clock(wall());
    write(action+'\n'+draft);
    const addr=engine.run(), page=engine.page();
    vault.before();
    stage.innerHTML=read(addr);
    vault.paintFiles();
    groups.afterRender(action);
    const holiday=$('.holiday-mini');
    if(holiday)holiday.append($('.holiday').cloneNode());
    const product=[1,2,4].includes(page);
    document.body.classList.toggle('using',product);
    persist(action);
    updateClock();
    if($('.flash')){const msg=$('.flash');setTimeout(()=>msg.remove(),3200)}
    if($('.modal-card')){
      $('.appbar').inert=true;
      const behind=$('.shell')||$('.sheet-page');
      if(behind)behind.inert=true;
      if($('.group-fields')){
        $('.group-fields').scrollTop=groupScroll||0;
        const active=$('.group-form [data-act="'+action+'"]');
        if(active)active.focus({preventScroll:true});
      }else ($('.modal-card textarea')||$('.modal-card button'))?.focus({preventScroll:true});
    }
    if($('.sheet-page')&&pageTop!==undefined&&!['publish','work','life','plaza','me'].includes(action))$('.sheet-page').scrollTop=pageTop;
    if($('.threads')&&listTop!==undefined&&['tick','peek','mute','close','call','card','send-menu'].includes(action))$('.threads').scrollTop=listTop;
    if($('.reply-box')&&action==='reply-post')$('.modal-card').scrollTop=$('.modal-card').scrollHeight;
    if($('.square')&&/^(topic-|scope-|recent$|activity$|search$|clear-search|by-author|reset-filters)/.test(action))$('.square').scrollTop=0;
    if(['tick','assistant-update'].includes(action)&&caret&&field()){
      field().focus({preventScroll:true}); field().setSelectionRange(...caret);
    }
    $('#home').hidden=page!==0;
    stage.hidden=page===0;
    document.body.classList.toggle('chat',page===1);
    document.body.classList.toggle('stories',page===3);
    document.body.classList.toggle('why',page===0);
    const menu=['home','chat','plaza','stories'][page];
    document.querySelectorAll('nav button').forEach(b=>b.setAttribute('aria-current',menu===b.dataset.act?'page':'false'));
    const tab=$('.scene-tabs [aria-pressed=true]');
    if(tab) tab.parentElement.scrollLeft=tab.offsetLeft-(tab.parentElement.clientWidth-tab.offsetWidth)/2;
    const entry=$('.try-input');
    if(entry){
      const submit=$('[data-act="hold"],[data-act="ask"]');
      const validate=()=>submit.disabled=!entry.value.trim();
      entry.addEventListener('input',validate);validate();
    }
    if(action==='edit-draft') $('.phone textarea')?.focus({preventScroll:true});
    clearTimeout(timer);
    const undo=$('[data-countdown]');
    if(undo){
      if(!deadline) deadline=performance.now()+1000*Number(undo.dataset.countdown);
      function tick(){
        const left=Math.ceil((deadline-performance.now())/1000);
        if(left<=0){ dispatch('deliver'); return }
        undo.textContent=left+' 秒后模拟送出';
        timer=setTimeout(tick,150);
      }
      tick();
    }else deadline=0;
    const log=$('.log');
    if(log) log.scrollTop=scroll!==undefined&&['tick','card','clock','close','mute','peek','send-menu'].includes(action)?scroll:log.scrollHeight;
    if($('form textarea')) $('form .red').disabled=!$('form textarea').value.trim()&&!$('form .media-card');
    if($('.compose-post textarea')) $('[data-act="publish"]').disabled=!$('.compose-post textarea').value.trim()&&!$('.forum-modal .media-card');
    if(['cancel-send','call-text'].includes(action)) field()?.focus({preventScroll:true});
    if(action==='search'&&$('.board-search input'))$('.board-search input').focus({preventScroll:true});
    drain();
    if(page!==3 || /^(stories|scene-\d+|next-scene|prev-scene|reset)$/.test(action)) window.scrollTo(0,0);
  }
  document.addEventListener('change',e=>{
    if(e.target.id==='attachment'||e.target.matches('.media-pick input')){
      return vault.attach(e.target.files[0],e.target)
    }
    if(e.target.id==='feed-sort')return dispatch(e.target.value);
    if(e.target.matches('.directory select')) dispatch(e.target.value);
  });
  document.addEventListener('input',e=>{
    if(e.target.id==='group-limit'){
      document.querySelectorAll('.group-sizes button').forEach(b=>b.setAttribute('aria-pressed',Number(b.dataset.act.slice(6))===e.target.valueAsNumber?'true':'false'));
    }
    if(e.target.matches('.find-number'))e.target.value=e.target.value.replace(/[^0-9]/g,'');
    if(e.target.matches('.write-area textarea'))$('#characters').textContent=Array.from(e.target.value).length+' / 2000';
    if(e.target.matches('form textarea')) $('form .red').disabled=!e.target.value.trim()&&!$('form .media-card');
    if(e.target.matches('.compose-post textarea')) $('[data-act="publish"]').disabled=!e.target.value.trim()&&!$('.forum-modal .media-card');
  });
  // Reorder while pressed. Pointer capture keeps the release tied to the original contact.
  document.addEventListener('pointerdown',e=>{
    const thread=e.target.closest('.desk .thread');
    if(thread && e.isPrimary && e.button===0)thread.setPointerCapture(e.pointerId);
    const row=e.target.closest('[data-act="open-person"]');
    if(!row || !e.isPrimary || e.button!==0) return;
    row.setPointerCapture(e.pointerId);
    row.parentElement.classList.add('reordered');
    row.addEventListener('lostpointercapture',()=>row.parentElement?.classList.remove('reordered'),{once:true});
  });
  document.addEventListener('click',async e=>{
    if(e.target.classList.contains('shade-panel'))return dispatch('close');
    const btn=e.target.closest('[data-act]');
    if(!btn) return;
    const action=btn.dataset.act;
    if(btn.closest('[data-busy]'))return warn('正在处理附件，请稍候。');
    if(action==='vault')return vault.dashboard();
    if(action==='api')return openAPI();
    if(action==='polish')return polish();
    if(action==='reset') return dialog.showModal();
    if(action==='save-local'&&!saved){
      try{localStorage.setItem(key+'.check','1');localStorage.removeItem(key+'.check')}
      catch{warn('此浏览器没有开放本机存储。本次仍可离线体验。');return}
    }
    if(action==='save-local'&&saved&&!window.confirm('关闭后将清除这个浏览器的本机存档和附件库。当前页面可继续使用，刷新后将丢失。请确认已备份需要的原件。'))return;
    if(action==='save-local'||action==='confirm'){
      if(storageBlocked||((saved||baseSnapshot)&&localStorage.getItem(key)!==baseSnapshot))return warn('存档有变化，请先刷新。');
      btn.disabled=true;stage.inert=true;
      try{await vault.changeSaving(!saved&&action==='save-local',action==='confirm')}
      catch{warn('无法调整附件存储，原存档未关闭。请检查浏览器空间和权限。');return}
      finally{btn.disabled=false;stage.inert=false}
    }
    if(action==='confirm'){clearAssistant();dialog.close();return dispatch('reset')}
    if(action==='mention'){
      const area=$('textarea');
      const tag=btn.textContent.trim();
      if(!area.value.includes(tag)){
        area.value=area.value.includes('@橘猫同学') ? area.value.replace('@橘猫同学',tag) : tag+' '+area.value;
      }
      area.dispatchEvent(new Event('input',{bubbles:true}));
      area.focus();
      return;
    }
    dispatch(action);
  });
  $('#cancel').onclick=()=>dialog.close();
  document.addEventListener('submit',e=>{e.preventDefault();if(!e.target.dataset.busy)dispatch('send')});
  document.addEventListener('keydown',e=>{
    if(apiPanel.open||groups.open()||vault.open())return;
    if(e.key==='Enter'&&!e.isComposing&&e.target.matches('.board-search input')){e.preventDefault();dispatch('search');return}
    if(e.target.id==='group-limit' && e.key==='Enter'){e.preventDefault(); e.target.blur(); return}
    if(e.key==='Escape'&&!dialog.open&&$('.modal-card')){dispatch('close');return}
    if(!e.isComposing && e.key==='Enter'&&!e.shiftKey&&e.target.matches('.modal-card:not(.forum-modal) textarea')){
      e.preventDefault();Array.from(document.querySelectorAll('.modal-card .red')).find(b=>b.offsetWidth)?.click();return;
    }
    if(document.body.classList.contains('stories')&&!dialog.open&&!e.target.matches('textarea, select')&&!e.metaKey&&!e.altKey&&!e.ctrlKey){
      if(e.key==='ArrowRight') dispatch('next-scene');
      if(e.key==='ArrowLeft') dispatch('prev-scene');
    }
    if(e.target.matches('form textarea')&&e.key==='Enter'&&!e.shiftKey&&!e.isComposing&&e.keyCode!==229){
      e.preventDefault();
      if(!e.target.closest('[data-busy]')&&(e.target.value.trim()||$('form .media-card'))) dispatch('send');
    }
  });
  startProduct();
  try{await vault.setup()}catch{storageBlocked=true;savingFailed=true;warn('未能打开附件库。旧存档未覆盖，请检查存储权限。')}
  dispatch((document.documentElement.hasAttribute('data-product')||location.hash==='#product'||location.pathname.endsWith('/product.html'))?'product':location.hash==='#stories'?'stories':'home');
  groups.onLink();
}
start().catch(showError);
