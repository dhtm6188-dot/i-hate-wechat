'use strict';
const $ = selector => document.querySelector(selector);
const dialog = $('dialog'), stage = $('#screen');
const decode = new TextDecoder();
function showError(){ $('#error').hidden = false }
async function start(){
  const binary=Uint8Array.from(atob('__WASM__'), c=>c.charCodeAt(0));
  const {instance}=await WebAssembly.instantiate(binary,{});
  const engine=instance.exports;
  let deadline=0, timer;
  function dispatch(action){
    const draft=$('textarea')?.value || '';
    for (const c of action+'\n'+draft) engine.input(c.codePointAt(0));
    const addr=engine.run(), length=engine.size(), page=engine.page();
    stage.innerHTML=decode.decode(new Uint8Array(engine.memory.buffer,addr,length));
    $('#home').hidden=page!==0;
    stage.hidden=page===0;
    document.body.classList.toggle('chat',page===1);
    document.body.classList.toggle('stories',page===3);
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
    if(log) log.scrollTop=log.scrollHeight;
    if($('form textarea')) $('form .red').disabled=!$('form textarea').value.trim();
    if(action==='send') $('textarea')?.focus({preventScroll:true});
    if(page!==3 || /^(stories|scene-\d+|next-scene|prev-scene|reset)$/.test(action)) window.scrollTo(0,0);
  }
  document.addEventListener('change',e=>{
    if(e.target.matches('.directory select')) dispatch(e.target.value);
  });
  document.addEventListener('input',e=>{
    if(e.target.matches('form textarea')) $('form .red').disabled=!e.target.value.trim();
  });
  // Reorder while pressed. Pointer capture keeps the release tied to the original contact.
  document.addEventListener('pointerdown',e=>{
    const row=e.target.closest('[data-act="open-person"]');
    if(!row || !e.isPrimary || e.button!==0) return;
    row.setPointerCapture(e.pointerId);
    row.parentElement.classList.add('reordered');
    row.addEventListener('lostpointercapture',()=>row.parentElement?.classList.remove('reordered'),{once:true});
  });
  document.addEventListener('click',e=>{
    const btn=e.target.closest('[data-act]');
    if(!btn) return;
    const action=btn.dataset.act;
    if(action==='reset') return dialog.showModal();
    if(action==='confirm'){dialog.close();return dispatch('reset')}
    if(action==='mention'){
      const area=$('textarea');
      if(!area.value.includes('@橘猫同学')) area.value='@橘猫同学 '+area.value;
      area.dispatchEvent(new Event('input',{bubbles:true}));
      area.focus();
      return;
    }
    dispatch(action);
  });
  $('#cancel').onclick=()=>dialog.close();
  document.addEventListener('submit',e=>{e.preventDefault();dispatch('send')});
  document.addEventListener('keydown',e=>{
    if(document.body.classList.contains('stories')&&!dialog.open&&!e.target.matches('textarea, select')&&!e.metaKey&&!e.altKey&&!e.ctrlKey){
      if(e.key==='ArrowRight') dispatch('next-scene');
      if(e.key==='ArrowLeft') dispatch('prev-scene');
    }
    if(e.target.matches('form textarea')&&e.key==='Enter'&&!e.shiftKey&&!e.isComposing&&e.keyCode!==229){
      e.preventDefault();
      if(e.target.value.trim()) dispatch('send');
    }
  });
  dispatch('stories');
}
start().catch(showError);
