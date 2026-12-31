  // Kept in this closure, separate from the Rust/localStorage snapshot.
  const apiPanel=$('#api-panel'), connections=[null,null], calls=new Map();
  let generation=0, dialogTask=null, polishResult='', sourceText='';
  const voices=[
    '你是橘猫AI助手。用自然、活泼的中文回答，给出具体有趣的建议，少用套话。',
    '你是橘猫AI助手。用严谨、清晰的中文回答，区分事实和推测，不确定时如实说明。',
    '你是橘猫AI助手。用温柔、体贴的中文回答，不催促，不替对方做决定。'
  ];
  function endpoint(text){
    let url;
    try{url=new URL(text.trim())}catch{throw Error('请填写完整的接口地址，包含 https://。')}
    const loop=['localhost','127.0.0.1'].includes(url.hostname);
    if((url.protocol!=='https:'&&!(url.protocol==='http:'&&loop))||url.username||url.password||url.hash||url.search)
      throw Error('请使用 HTTPS 或本机地址，不要在网址中填写凭据、参数或片段。');
    const path=url.pathname.replace(/\/+$/,'');
    url.pathname=!path?'/v1/chat/completions':path.endsWith('/chat/completions')?path:path+'/chat/completions';
    return url.href;
  }
  async function ask(cfg,text,role,signal){
    if(!text.trim())throw Error('请先输入问题。')
    const controller=new AbortController();
    const timer=setTimeout(()=>controller.abort(),45000);
    const stop=()=>controller.abort();
    signal.addEventListener('abort',stop,{once:true});
    try{
      if(signal.aborted)throw Error('请求已取消。');
      const headers={'Content-Type':'application/json'};
      if(cfg.key)headers.Authorization='Bearer '+cfg.key;
      let response;
      try{
        response=await fetch(cfg.url,{method:'POST',headers,credentials:'omit',redirect:'error',
          cache:'no-store',referrerPolicy:'no-referrer',signal:controller.signal,
          body:JSON.stringify({model:cfg.model,stream:false,messages:[{role:'system',content:role},{role:'user',content:text}]})});
      }catch{
        throw Error(signal.aborted?'请求已取消。':controller.signal.aborted?'请求超时，请稍后再试。':'无法连接。请检查地址、网络和接口的跨域许可（CORS）。')
      }
      if(!response.ok)throw Error('接口返回 HTTP '+response.status+'。请检查地址、凭据、额度或模型。');
      const data=await response.json().catch(()=>null);
      const answer=data?.choices?.[0]?.message?.content;
      if(typeof answer!=='string'||!answer.trim())throw Error('没有收到文字回复，请使用兼容 Chat Completions 的接口。');
      if(cfg.key && answer.includes(cfg.key))throw Error('回复包含凭据，已拦截。');
      return answer.trim().slice(0,10000);
    }finally{clearTimeout(timer);signal.removeEventListener('abort',stop)}
  }
  function stopCalls(space){
    for(const call of calls.values()) if(call.space===space) call.controller.abort();
  }
  function clearAssistant(){
    generation++;
    for(const who of [0,1]){stopCalls(who);connections[who]=null}
    calls.clear();apiPanel.close();
  }
  function drain(){
    for(let task=read(engine.next_job());task;task=read(engine.next_job())){
      const [id,who,voice,...rest]=task.split('\n');
      const space=Number(who),cfg=connections[space];
      if(!cfg)continue;
      const runId=generation,controller=new AbortController();
      calls.set(id,{controller,space});
      const finish=(ok,value)=>{
        if(generation!==runId)return;
        calls.delete(id);
        write(value);
        if(!engine.complete_job(Number(id),ok))return;
        if(identityMatches(space)&&document.body.classList.contains('using')) dispatch('assistant-update');
        else persist('assistant-update');
      };
      ask(cfg,rest.join('\n'),voices[Number(voice)],controller.signal)
        .then(value=>finish(1,value),e=>finish(0,'橘猫AI助手 · '+e.message));
    }
  }
  const identityMatches=space=>engine.identity()===space;
  function setApiHTML(html){
    apiPanel.innerHTML='<div class="heading"><h3>橘猫AI助手</h3><button class="api-x" data-api="close" aria-label="关闭">×</button></div>'+html+'<p role="status" class="api-status"></p>';
    if(!apiPanel.open)apiPanel.showModal();
  }
  function openAPI(){
    const who=engine.identity(),cfg=connections[who];
    setApiHTML(`<div class="api-intro"><span class="avatar a2"></span><div><b>${who?'工作':'生活'}号 · 个人 API</b><small>${cfg?'已启用，仅本页有效':'默认离线，按需接入'}</small></div></div>
      <label>接口地址<input type="url" id="api-url" placeholder="https://你的服务地址/v1" autocomplete="off" spellcheck="false"></label>
      <small>兼容 Chat Completions，支持 /v1 或完整路径。本机可用 http://127.0.0.1:端口/v1。</small>
      <label>模型名称<input id="api-model" placeholder="填写服务商提供的模型 ID" autocomplete="off" spellcheck="false"></label>
      <label>API Key<input type="password" id="api-key" autocomplete="off" placeholder="仅当前页面使用，本机无密钥时可留空"></label>
      <label>回复风格<select id="api-style"><option>活泼</option><option>严谨</option><option>温柔</option></select></label>
      <p class="api-privacy">仅向你指定的服务发送本次问题或主动润色的正文。测试会发送一句问候。请求可能计费，请确认服务可信。密钥不写入本机存档，刷新后需重新接入。</p>
      <div class="api-buttons">${cfg?'<button data-api="off">断开并清除</button>':''}<button data-api="test">测试连接</button><button class="red" data-api="apply">启用 API</button></div>`);
    $('#api-style').selectedIndex=engine.voice();
    if(cfg){$('#api-url').value=cfg.url;$('#api-model').value=cfg.model;$('#api-key').value=cfg.key}
    $('#api-url').addEventListener('input',()=>{if(cfg)$('#api-key').value=''});
  }
  function readConfig(){
    const url=endpoint($('#api-url').value),model=$('#api-model').value.trim(),key=$('#api-key').value.trim();
    if(!model)throw Error('请填写模型名称。');
    if(!key&&!['localhost','127.0.0.1'].includes(new URL(url).hostname))throw Error('请填写 API Key。');
    if(key&&!/^[\x21-\x7e]+$/.test(key))throw Error('请检查密钥中是否有空格或换行。');
    return {url,model,key};
  }
  function polish(){
    const area=$('.write-area textarea');
    if(!area?.value.trim())return warn('先写点内容，再请橘猫AI助手润色。');
    if(!connections[engine.identity()])return openAPI();
    sourceText=area.value;polishResult='';
    setApiHTML('<h4>润色广场正文</h4><p class="api-privacy">只发送下方文字。附件、作者和其他帖子都不会发送。结果由你选择是否采用。</p><pre id="polish-text"></pre><div class="api-buttons"><button data-api="close">保留原文</button><button class="red" data-api="polish">开始润色</button></div>');
    $('#polish-text').textContent=sourceText;
  }
  apiPanel.addEventListener('close',()=>{
    dialogTask?.abort();dialogTask=null;apiPanel.replaceChildren();
    sourceText='';polishResult='';
  });
  apiPanel.addEventListener('click',async e=>{
    const btn=e.target.closest('[data-api]');if(!btn)return;
    const op=btn.dataset.api,who=engine.identity(),status=$('.api-status');
    if(op==='close')return apiPanel.close();
    if(op==='use'){
      const area=$('.write-area textarea');
      if(area&&area.value===sourceText&&polishResult){
        area.value=polishResult;area.dispatchEvent(new Event('input',{bubbles:true}));apiPanel.close();
      }
      return;
    }
    if(dialogTask)return;
    try{
      if(op==='off'||op==='apply'){
        const cfg=op==='off'?null:readConfig();
        stopCalls(who);connections[who]=cfg;
        engine.configure_ai(who,Number(!!cfg),$('#api-style').selectedIndex);
        apiPanel.close();dispatch('assistant-update');
        return warn(cfg?'已启用当前身份的个人 API':'已清除当前身份的 API 配置');
      }
      const testing=op==='test',cfg=testing?readConfig():connections[who];
      dialogTask=new AbortController();
      const signal=dialogTask.signal;
      status.textContent=testing?'正在测试连接…':'橘猫AI助手正在润色…';
      for(const el of apiPanel.querySelectorAll('input, select, .api-buttons button:not([data-api="close"])'))el.disabled=true;
      const answer=await ask(cfg,testing?'你好，请只回复「连接成功」。':sourceText,
        testing?'请简短回复。':voices[engine.voice()]+' 请润色这段文字，保留原意和事实，不添加信息，只输出润色后的正文，最多 2000 字。',signal);
      if(signal.aborted||!status.isConnected)return;
      if(testing)status.textContent='连接成功。点「启用 API」后生效。';
      else{
        if(answer.length>2000)throw Error('结果超过 2000 字，原文已保留。');
        polishResult=answer;$('#polish-text').textContent=answer;
        status.textContent='请检查润色结果，采用后仍可编辑。';
        btn.dataset.api='use';btn.textContent='采用结果';
      }
    }catch(e){status.textContent=e.message}
    finally{
      if(status.isConnected){
        dialogTask=null;
        for(const el of apiPanel.querySelectorAll('input,select,button'))el.disabled=false;
      }
    }
  });
  function attach(file){
    const area=$('.write-area textarea');if(!file||!area)return;
    if(file.size>768*1024||file.size===0||!['image/png','image/jpeg','image/webp','text/plain','application/pdf'].includes(file.type))return warn('请选一份不超过 768 KB 的 PNG、JPG、WebP、TXT 或 PDF。');
    const reader=new FileReader();
    reader.onload=()=>{
      if(!area.isConnected)return warn('页面已切换，请重新选择附件。');
      write(file.name.replace(/[\r\n]/g,' ')+'\n'+reader.result);
      if(engine.attach_file())dispatch('attached');else warn('无法添加该附件。')
    };
    reader.onerror=()=>warn('读取附件失败。');reader.readAsDataURL(file);
  }
