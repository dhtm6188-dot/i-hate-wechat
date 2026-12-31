'use strict';
const $ = selector => document.querySelector(selector);
const dialog = $('dialog'), stage = $('#screen');
const decode = new TextDecoder();
function showError(){ $('#error').hidden = false }
async function start(){
  const binary=Uint8Array.from(atob('__WASM__'), c=>c.charCodeAt(0));
  const {instance}=await WebAssembly.instantiate(binary,{});
  const engine=instance.exports;
  function dispatch(action){
    const draft=$('textarea')?.value || '';
    for (const c of action+'\n'+draft) engine.input(c.codePointAt(0));
    const addr=engine.run(), length=engine.size(), page=engine.page();
    stage.innerHTML=decode.decode(new Uint8Array(engine.memory.buffer,addr,length));
    $('#home').hidden=page!==0;
    stage.hidden=page===0;
    document.body.classList.toggle('chat',page===1);
    document.querySelectorAll('nav button').forEach((b,i)=>b.setAttribute('aria-current',page===i?'page':'false'));
    const log=$('.log');
    if(log) log.scrollTop=log.scrollHeight;
    if($('textarea')) $('form .red').disabled=!$('textarea').value.trim();
    if(action==='send') $('textarea')?.focus({preventScroll:true});
    window.scrollTo(0,0);
  }
  document.addEventListener('input',e=>{
    if(e.target.matches('textarea')) $('form .red').disabled=!e.target.value.trim();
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
    if(e.target.matches('textarea')&&e.key==='Enter'&&!e.shiftKey&&!e.isComposing&&e.keyCode!==229){
      e.preventDefault();
      if(e.target.value.trim()) dispatch('send');
    }
  });
  dispatch('home');
}
start().catch(showError);
