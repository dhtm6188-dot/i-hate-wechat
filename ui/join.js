  // Hosted groups are separate from the private in-memory demo. The HTML file
  // alone never contacts a group server. A QR cannot select an arbitrary host.
  const groups=(()=>{
    const hosted=document.documentElement.hasAttribute('data-shared') && /^https?:$/.test(location.protocol);
    const box=$('#join-panel');
    const escape=s=>String(s).replace(/[&<>"']/g,c=>({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;',"'":'&#39;'}[c]));
    const button=(op,label,cls='')=>'<button type="button" data-group="'+op+'" class="'+cls+'">'+label+'</button>';
    const themes=['日常闲聊','周末约伴','兴趣同好','美食探店','互助问答','一起做事'];
    const numberOK=n=>/^[1-9][0-9]{5}$/.test(n);
    const space=()=>engine.identity()?'工作号':'生活号';
    const nickname=()=>read(engine.group_preview(0));
    const nonce=()=>Array.from(crypto.getRandomValues(new Uint32Array(4))).join('-');
    let sharedFiles=new Map(), remoteURLs=[],chosen=null;
    let version=0, stream, frame, poll, info, resume, draft, creation, targetServer=hosted, mode='', qrData='', scope=0;
    const drafts=new Map(),cache=[null,null];
    const live=n=>version===n && box.open && scope===engine.identity();
    function stop(){
      clearTimeout(frame);clearTimeout(poll);
      remoteURLs.forEach(url=>URL.revokeObjectURL(url));remoteURLs=[];chosen=null;sharedFiles.clear();
      stream?.getTracks().forEach(t=>t.stop());stream=null;
    }
    function paint(name,title,content){
      version++;stop();mode=name;scope=engine.identity();
      box.dataset.mode=name;box.setAttribute('aria-label',title);
      box.innerHTML='<div class="heading"><h3>'+title+'</h3>'+button('dismiss','×','dismiss')+'</div>'+content+'<p role="status" id="join-status"></p>';
      box.querySelector('.dismiss').setAttribute('aria-label','关闭');
      if(!box.open)box.showModal();
      box.scrollTop=0;
    }
    function dismiss(){
      version++;stop();if(box.open)box.close();box.replaceChildren();resume=null;info=null;mode='';
    }
    box.addEventListener('cancel',e=>{e.preventDefault();dismiss()});
    box.addEventListener('close',()=>{if(!box.open)stop()});
    window.addEventListener('pagehide',stop);
    document.addEventListener('visibilitychange',()=>{if(document.hidden&&box.open&&mode==='scan'){stop();lookup();say('已停止相机。')}});
    function say(text){const el=$('#join-status');if(el)el.textContent=text}
    function local(n){
      const raw=read(engine.group_preview(Number(n)));
      if(!raw)throw Error('本机当前身份下没有这个群。跨设备请打开同一自托管站点。');
      if(raw==='expired')throw Error('这个群已到期。');
      const [name,theme,cap,held,expiry,joined,...members]=raw.split('\n');
      return {local:true,name,theme,limit:Number(cap),held:Number(held),expiry,joined:joined==='1',members,number:n};
    }
    async function request(route,data={}){
      if(!hosted)throw Error('本机版不连接群服务。');
      let res;
      const controller=new AbortController(),timeout=setTimeout(()=>controller.abort(),route==='share'?90000:12000);
      try{
        res=await fetch('/groups/'+route,{method:'POST',redirect:'error',credentials:'same-origin',cache:'no-store',
          signal:controller.signal,headers:{'Content-Type':'application/json','X-IHW':'1'},
          body:JSON.stringify({...data,space:engine.identity()})});
        const j=await res.json();
        if(!res.ok)throw Object.assign(Error(j.error||'群服务暂不可用。'),{status:res.status});
        return j;
      }catch(e){if(e.status)throw e;throw Error('暂时无法连接群服务，请稍后重试。')}
      finally{clearTimeout(timeout)}
    }
    async function guarded(fn){
      const v=version;
      try{await fn(v)}catch(e){
        if(!live(v))return;
        if(e.status===401){
          resume=fn;
          paint('login','连接自托管站点','<p>首次使用需要站点管理员提供的访问口令。口令与六位群号不同，不会放进二维码。当前浏览器保留 30 天身份，清除站点数据会失去它。</p><label>站点访问口令<input type="password" id="join-key" maxlength="256" autocomplete="off"></label>'+button('connect','连接此站点','red'));
          $('#join-key').focus()
        }else say(e.message)
      }
    }
    function lookup(){
      const example=hosted?'':read(engine.group_preview(1));
      paint('lookup','加入群聊',
        '<p>'+(hosted?'输入本站群号，或扫描同一站点的邀请二维码。':'本机体验仅能查找当前身份下的示例群。跨设备加入需连接同一自托管站点。')+'</p>'+
        '<label>六位群号<input type="text" id="join-number" inputmode="numeric" autocomplete="off" maxlength="6" placeholder="输入群号"></label>'+
        button('preview','查看群资料','red')+
        '<div class="scan-row">'+button('scan','扫一扫')+'<label>从图片识别<input type="file" accept="image/*" id="join-file"></label></div>'+
        (example?button('example','试试待接受的邀请 · '+example,'example'):'')+
        '<small>先查看群名和成员。只有你确认后才会加入。</small>');
    }
    function heading(g){
      const expires=g.expiry||(g.expires?new Date(g.expires*1000).toLocaleString('zh-CN',{month:'numeric',day:'numeric',hour:'2-digit',minute:'2-digit'})+' 到期':'长期群');
      return '<div class="join-title"><span class="join-emblem">'+read(engine.group_icon(g.theme))+'</span><div><b>'+escape(g.name)+'</b><small>'+themes[g.theme]+' · '+escape(expires)+'</small></div></div>';
    }
    function showPreview(g){
      info=g;
      const left=Math.max(0,g.limit-g.members.length-(g.held||0));
      const people=g.members.map((name,i)=>'<li><span class="av'+i%5+'">'+escape(Array.from(name)[0])+'</span><b>'+escape(name)+'</b>'+(i===0?'<small>群主</small>':'')+'</li>').join('');
      const prefix='<div class="join-numberline">'+(g.local?'本机群':'共享群')+' · 群号 '+g.number+'</div>';
      const prompt=g.joined?button('enter','进入群聊','red'):!left?'<p>群聊已满，暂时不能加入。</p>':
        (g.local?'':'<label>群昵称<input maxlength="18" id="join-nick" placeholder="换个群内昵称" autocomplete="off" value="'+escape(g.members.includes(nickname())?'':nickname())+'"></label>')+
        button('confirm','加入群聊','red');
      paint('preview','群聊预览',prefix+heading(g)+
        '<div class="members-title"><b>群成员 · '+g.members.length+'/'+g.limit+'</b><small>剩余 '+left+' 个名额</small></div><ul class="roster">'+people+'</ul>'+
        '<p class="join-tip">'+(g.joined?'你已加入这个群。':('将使用'+space()+'加入。预览不通知群成员，加入前的消息不可见。'))+'</p>'+
        prompt+button('dismiss',g.joined?'返回':'暂不加入','quiet'));
    }
    function preview(number,localOnly=false){
      if(!numberOK(number)){say('请输入六位数字群号。');return}
      if(!hosted||localOnly){
        try{showPreview(local(number))}catch(e){warn(e.message);say(e.message)}
        return
      }
      paint('loading','群聊预览','<p>正在查询群资料…</p>');
      guarded(async v=>{const g=await request('preview',{number});if(live(v))showPreview(g)});
    }
    function drawQR(payload){
      const qr=qrcode(0,'M');qr.addData(payload,'Byte');qr.make();
      const c=$('#invite-qr'),size=qr.getModuleCount(),unit=16;
      c.width=c.height=(size+8)*unit;
      const ctx=c.getContext('2d');
      ctx.fillStyle='#fff';ctx.fillRect(0,0,c.width,c.height);
      ctx.fillStyle='#19191b';
      for(let y=0;y<size;y++)for(let x=0;x<size;x++)if(qr.isDark(y,x))ctx.fillRect((x+4)*unit,(y+4)*unit,unit,unit);
      const link=$('#qr-save');link.href=c.toDataURL('image/png');link.download='群聊邀请-'+info.number+'.png';
    }
    function card(g){
      info=g;
      qrData=g.local?'IHW:LOCAL:'+g.number:location.origin+'/#join='+g.number;
      const actions=g.closed?'<p>群主已关闭新成员加入。</p>':'<canvas id="invite-qr" aria-label="群邀请二维码"></canvas>'+
        '<div class="scan-row">'+button('copy',g.local?'复制群号':'复制邀请链接')+'<a id="qr-save">保存二维码</a></div>';
      paint('card','群号与二维码',heading(g)+'<div class="numberline">群号 '+button('code',g.number)+'</div>'+actions+
        '<small>'+(g.local?'本机群二维码只在这份体验数据里有效。不同设备请使用自托管站点创建共享群。':'二维码只含本站地址和群号。持有站点口令和群号的人可以预览昵称并加入。')+'</small>'+
        (g.joined&&!g.local?button('enter','进入群聊','red'):'')+button('view','查看入群预览','quiet')+(g.owner?button('gate',g.closed?'重新开放加入':'关闭新成员加入','quiet'):''));
      if(!g.closed)drawQR(qrData);
    }
    async function copy(text){
      try{await navigator.clipboard.writeText(text);say('已复制')}
      catch{say('请手动复制：'+text)}
    }
    function decodeCode(raw){
      if(!hosted&&/^IHW:LOCAL:[1-9]\d{5}$/.test(raw))return raw.slice(-6);
      if(numberOK(raw))return raw;
      if(hosted && raw.startsWith(location.origin+'/#join=') && numberOK(raw.slice((location.origin+'/#join=').length)))return raw.slice(-6);
      throw Error(hosted?'请使用本站的共享群二维码。':'这不是本机群二维码。若是站点邀请，请用系统相机打开原站点。')
    }
    function decodeImage(source,width,height){
      const size=Math.min(1,1300/Math.max(width,height));
      const c=document.createElement('canvas');
      c.width=Math.round(width*size);c.height=Math.round(height*size);
      const ctx=c.getContext('2d',{willReadFrequently:true});
      ctx.drawImage(source,0,0,c.width,c.height);
      return jsQR(ctx.getImageData(0,0,c.width,c.height).data,c.width,c.height,{inversionAttempts:'dontInvert'})?.data;
    }
    async function scanFile(file){
      if(!file)return;
      const v=version;
      try{
        if(file.size>12*1024*1024)throw Error('请选择 12 MB 以内的图片。');
        const img=await createImageBitmap(file);
        if(!live(v)){img.close();return}
        let raw;
        try{raw=decodeImage(img,img.width,img.height)}finally{img.close()}
        if(!raw)throw Error('未识别出二维码，请换一张清晰图片或手动输入群号。');
        preview(decodeCode(raw));
      }catch(e){say(e.message||'无法读取图片。')}
    }
    async function scan(){
      paint('scan','扫描群二维码','<video id="qr-video" autoplay muted playsinline></video><small>只在本机识别，不上传画面。</small>'+button('lookup','返回输入群号','quiet'));
      const v=version;
      try{
        const active=await navigator.mediaDevices.getUserMedia({video:{facingMode:{ideal:'environment'}},audio:false});
        if(!live(v)||document.hidden){active.getTracks().forEach(t=>t.stop());return}
        stream=active;
        const video=$('#qr-video');video.srcObject=active;await video.play();
        const tick=()=>{
          if(!live(v)||!stream)return;
          try{
            const raw=video.videoWidth&&decodeImage(video,video.videoWidth,video.videoHeight);
            if(raw){preview(decodeCode(raw));return}
          }catch(e){say(e.message)}
          frame=setTimeout(tick,240);
        };
        tick()
      }catch{
        if(live(v)){lookup();say('相机不可用。可从图片识别，或输入群号。')}
      }
    }
    function setTarget(shared){
      const form=$('.group-form');
      targetServer=shared&&hosted;
      if(!form?.querySelector('.group-target'))return;
      form.classList.toggle('shared-form',targetServer);
      form.querySelectorAll('.group-target button').forEach(b=>b.setAttribute('aria-pressed',String((b.dataset.group==='target-server')===targetServer)));
    }
    function prepare(){
      const name=$('.group-name textarea').value.trim(),limit=$('#group-limit').valueAsNumber;
      const theme=Number($('.theme-grid [aria-pressed=true]').dataset.act.split('-')[1]);
      const days={day:1,week:7,keep:0}[$('.group-expiry [aria-pressed=true]').dataset.act];
      if(!name||!Number.isInteger(limit)||limit<2||limit>12)return warn('请填写群名，人数上限为 2～12。');
      creation={name,limit,days,theme,nonce:nonce()};
      paint('create','创建共享群聊',heading({...creation,expiry:days?days+' 天后到期':'长期群'})+
        '<label>你的群昵称<input id="join-nick" maxlength="18" value="'+escape(nickname())+'"></label>'+
        '<p>使用'+space()+'创建，最多 '+limit+' 人。群名和成员昵称会显示在本站的入群预览中。共享群消息保存在站点服务器，未做端到端加密。</p>'+
        button('publish','创建并获取二维码','red')+button('dismiss','返回修改','quiet'));
    }
    function afterRender(action){
      if(action==='reset'){drafts.clear();cache.fill(null)}
      if(hosted&&$('.clock span'))$('.clock span').textContent='自托管';
      if(action==='new-group')targetServer=hosted;
      setTarget(targetServer);
      if(hosted&&$('#shared-rooms')){renderList();if(['groups','chat','life','work'].includes(action))list(false)}
    }
    function rows(rooms){
      return rooms.map(g=>'<button class="remote-row" data-group="remote" data-number="'+g.number+'"><span class="join-emblem">'+read(engine.group_icon(g.theme))+'</span><span><b>'+escape(g.name)+'</b><small>共享群 · '+g.number+'</small></span></button>').join('');
    }
    function renderList(){
      const list=$('#shared-rooms');
      if(list)list.innerHTML=rows(cache[engine.identity()]||[]);
    }
    async function list(show){
      const who=engine.identity();
      if(show)paint('list','我的共享群','<p>正在读取…</p>');
      const load=async v=>{
        const result=await request('list');
        cache[who]=result.rooms;
        if(who!==engine.identity())return;
        renderList();
        if(show&&live(v))paint('list','我的共享群',rows(result.rooms)+(result.rooms.length?'':'<p>还没有共享群聊。</p>')+button('lookup','加入群聊','red'));
      };
      if(show)await guarded(load);else await load(version).catch(()=>{});
    }
    function fileRow(m){
      if(!m.file)return '<p>'+escape(m.text)+'</p>';
      sharedFiles.set(m.id,m.file);
      const label=m.file.type.startsWith('video/')?'加载视频':m.file.type.startsWith('image/')?'查看图片':'下载文件';
      return '<button class="remote-file" data-group="fetch-file" data-note="'+m.id+'">'+escape(m.file.name)+' · '+vault.bytes(m.file.size)+'<br>'+label+'</button>';
    }
    async function binaryRequest(upload,payload,file,route){
      const header=new TextEncoder().encode(JSON.stringify({...payload,space:engine.identity()}));
      const prefix=new DataView(new ArrayBuffer(4));prefix.setUint32(0,header.length);
      const body=upload?new Blob([prefix,header,file]):header;
      const ctl=new AbortController(),timer=setTimeout(()=>ctl.abort(),60000);
      try{
        const response=await fetch('/groups/'+(route||(upload?'upload':'download')),{method:'POST',credentials:'same-origin',cache:'no-store',redirect:'error',
          headers:{'X-IHW':'1','Content-Type':upload?'application/octet-stream':'application/json'},body,signal:ctl.signal});
        if(!response.ok)throw Error((await response.json().catch(()=>null))?.error||'文件传输失败，请稍后重试。');
        return upload?response.json():response.blob()
      }finally{clearTimeout(timer)}
    }
    async function fetchFile(btn){
      const v=version,id=Number(btn.dataset.note),f=sharedFiles.get(id),group=info.number;
      if(!f||!numberOK(group)||!Object.hasOwn(vault.formats,f.type)||!/^[0-9a-f]{64}$/.test(f.id))return;
      const k='shared:'+scope+':'+f.id;
      say('正在打开附件…');
      let blob=await vault.recall(k);
      if(!blob){
        blob=await binaryRequest(false,{number:group,id});
        if(blob.size!==f.size||await vault.digest(blob)!==f.id)throw Error('文件与原件不一致，未打开。');
        if(!live(v))return;
        await vault.remember(k,blob,scope+':'+group)
      }
      if(!live(v)||!btn.isConnected)return;
      const url=URL.createObjectURL(blob.slice(0,blob.size,f.type));remoteURLs.push(url);
      const div=document.createElement('div');div.className='remote-open';
      const video=f.type.startsWith('video/');
      if(video||f.type.startsWith('image/')){
        const player=document.createElement(video?'video':'img');
        if(video){player.controls=true;player.playsInline=true}
        player.src=url;div.append(player)
      }
      const link=document.createElement('a');link.textContent='保存 '+f.name;
      link.href=url;link.download=f.name.replace(/[^a-zA-Z0-9_.一-龥-]/gu,'_');
      if(!link.download.toLowerCase().endsWith('.'+vault.formats[f.type]))link.download+='.'+vault.formats[f.type];
      div.append(link);btn.replaceWith(div);say('');div.scrollIntoView({block:'nearest'});
    }
    function chat(g){
      info=g;
      const key=engine.identity()+':'+g.number;
      paint('room',escape(g.name),'<div class="remote-bar"><small>共享群 · '+g.number+' · <span id="live-count">'+g.members.length+'</span> 人</small>'+button('members','成员')+button('share','群二维码')+'</div>'+
        '<div id="remote-log" role="log"></div><small>加入后最近 60 条 · 文件点开才下载 · 存于本站</small>'+
        '<div id="upload-picked"></div><div class="remote-compose"><label class="media-pick">＋<input type="file" id="shared-attachment" aria-label="群聊附件" accept="image/png,image/jpeg,image/webp,video/mp4,video/quicktime,video/webm,text/plain,application/pdf"></label><textarea id="live-text" maxlength="500" aria-label="共享群消息" placeholder="发给这个共享群…"></textarea>'+button('send','发送','red')+'</div>');
      const v=version;
      draft=drafts.get(key)||{text:'',nonce:nonce()};$('#live-text').value=draft.text;
      $('#live-text').oninput=e=>{draft={text:e.target.value,nonce:nonce()};drafts.set(key,draft)};
      async function refresh(){
        if(!live(v))return;
        try{
          if(!document.hidden){
            const data=await request('read',{number:g.number});
            if(live(v))showMessages(data)
          }
        }catch(e){if(live(v)){say(e.message);if([401,403,410].includes(e.status)){stop();return}}}
        if(live(v))poll=setTimeout(refresh,2500);
      }
      refresh();list(false);
    }
    function showMessages(data){
      const log=$('#remote-log');
      if(!log||data.group.number!==info.number)return;
      if(Number(log.dataset.last||0)>(data.messages.at(-1)?.id||0))return;
      info=data.group;
      $('#live-count').textContent=info.members.length;
      const end=log.scrollHeight-log.clientHeight-log.scrollTop<60;
      const last=data.messages.at(-1)?.id||0;
      if(String(last)===log.dataset.last)return;
      log.dataset.last=last;
      // A poll must not interrupt a video or download that was explicitly opened.
      const visible=new Set(data.messages.map(m=>String(m.id)));
      for(const row of log.querySelectorAll('[data-mid]'))if(!visible.has(row.dataset.mid)){
        for(const link of row.querySelectorAll('a[download]'))URL.revokeObjectURL(link.href);
        row.remove();sharedFiles.delete(Number(row.dataset.mid));
      }
      if(!data.messages.length)log.innerHTML='<p>从你加入这一刻开始聊吧。</p>';
      else log.querySelector(':scope > p')?.remove();
      for(const m of data.messages){
        if(log.querySelector('[data-mid="'+m.id+'"]'))continue;
        log.insertAdjacentHTML('beforeend','<div data-mid="'+m.id+'" class="remote-message '+(m.mine?'own':'')+'"><small>'+escape(m.nick)+'</small>'+fileRow(m)+'</div>')
      }
      if(end)log.scrollTop=log.scrollHeight;
    }
    async function accept(){
      const g=info;
      if(g.local){
        const n=g.number;dismiss();dispatch('accept-number-'+n);return;
      }
      if(g.joined){chat(g);return}
      const nick=$('#join-nick').value.trim();
      if(!nick)return say('请填写群昵称。');
      const v=version;
      try{
        const joined=await request('join',{number:g.number,nick,revision:g.revision,ticket:g.ticket});
        if(live(v)){dispatch('groups');chat(joined)}
      }catch(e){
        if(!live(v))return;
        if(e.status===409||e.status===401){
          try{const latest=await request('preview',{number:g.number});if(live(v)){showPreview(latest);say(e.message)}}
          catch{preview(g.number)}
        }else say(e.message)
      }
    }
    /*GALLERY*/
    async function handle(btn){
      const op=btn.dataset.group;
      if(hosted){
        if(op==='gallery')return gallery();
        if(op==='older')return gallery(galleryPosts.at(-1).id);
        if(op==='share-new')return shareNew();
        if(op==='share-now')return shareFile();
        if(op.startsWith('original-'))return fetchOriginal(btn,galleryPosts[Number(op.slice(9))]);
        if(op.startsWith('unshare-')){
          const post=galleryPosts[Number(op.slice(8))];
          if(post?.mine){
            if(!confirm('撤下这条分享？已下载的副本无法收回。'))return;
            const v=version;
            await request('unshare',{id:post.id});
            if(live(v))return gallery();
            return
          }
        }
      }
      switch(op){
        case 'target-server':return setTarget(true);
        case 'target-local':return setTarget(false);
        case 'dismiss':return dismiss();
        case 'lookup':return lookup();
        case 'preview':return preview($('#join-number').value.trim());
        case 'example':return preview(read(engine.group_preview(1)),true);
        case 'local-card':return card(local(btn.dataset.number));
        case 'local-preview':return preview(btn.dataset.number,true);
        case 'view':return preview(info.number,info.local);
        case 'scan':return scan();
        case 'create':return prepare();
        case 'list':return list(true);
        case 'remote':return preview(btn.dataset.number);
        case 'members':return preview(info.number);
        case 'code':return copy(info.number);
        case 'copy':return copy(qrData);
        case 'share':return card(info);
        case 'confirm':case 'enter':return accept();
        case 'connect':{
          const v=version,key=$('#join-key').value.trim();
          if(!key)return say('请输入访问口令。');
          await request('connect',{key});
          if(!live(v))return;
          const next=resume;resume=null;paint('loading','已连接','<p>正在读取站点资料…</p>');await guarded(next);return;
        }
        case 'publish':{
          const nick=$('#join-nick').value.trim();
          if(!nick)return say('请填写群昵称。');
          const details={...creation,nick};
          await guarded(async v=>{
            const g=await request('create',details);
            if(live(v)){dispatch('groups');card(g);list(false)}
          });return
        }
        case 'gate':{
          const v=version;const g=await request('gate',{number:info.number,closed:!info.closed});
          if(live(v))card(g);return
        }
        case 'fetch-file':return fetchFile(btn);
        case 'remove-upload':chosen=null;$('#upload-picked').replaceChildren();$('#shared-attachment').value='';return;
        case 'upload':{
          if(!chosen)return;
          const v=version,upload=chosen;
          say('正在上传到当前群…');
          const data=await binaryRequest(true,{number:info.number,name:upload.file.name,type:upload.file.type,nonce:upload.nonce},upload.file);
          if(!live(v))return;
          if(upload===chosen){chosen=null;$('#upload-picked').replaceChildren();$('#shared-attachment').value=''}
          showMessages(data);say('');return
        }
        case 'send':{
          const v=version,sent=draft;
          if(!sent.text.trim())return;
          const data=await request('send',{number:info.number,...sent});
          if(!live(v))return;
          showMessages(data);say('');
          if(draft===sent){$('#live-text').value='';draft={text:'',nonce:nonce()};drafts.delete(scope+':'+info.number)}
          return
        }
      }
    }
    document.addEventListener('click',async e=>{
      const btn=e.target.closest('[data-group]');
      if(!btn||btn.disabled)return;
      btn.disabled=true;
      try{await handle(btn)}catch(err){if(box.open)say(err.message);else warn(err.message)}
      finally{btn.disabled=false}
    });
    box.addEventListener('keydown',e=>{
      if(e.key!=='Enter'||e.isComposing||e.shiftKey||e.target.tagName==='BUTTON')return;
      const action={lookup:'preview',login:'connect',create:'publish',room:'send'}[mode];
      if(action){e.preventDefault();box.querySelector('[data-group="'+action+'"]').click()}
    });
    box.addEventListener('change',e=>{
      if(e.target.id==='shared-attachment'){
        const file=e.target.files[0];if(!file)return;
        if(!file.size||file.size>vault.maxFile||['image/heic','image/heif'].includes(file.type)||!Object.hasOwn(vault.formats,file.type)||Array.from(file.name).length>100){
          say('请选择文件名不超过 100 字的图片、视频、PDF 或 TXT，最大 16 MiB。');e.target.value='';return
        }
        chosen={file,nonce:nonce()};say('');
        $('#upload-picked').innerHTML='<span>'+escape(file.name)+' · '+vault.bytes(file.size)+'</span>'+button('remove-upload','取消')+button('upload','发送附件');
        return;
      }
      if(e.target.id==='join-file'){scanFile(e.target.files[0]);e.target.value=''}});
    box.addEventListener('input',e=>{if(e.target.id==='join-number')e.target.value=e.target.value.replace(/\D/g,'')});
    function onLink(){
      if(!hosted)return;
      const resetText=document.querySelector('#dialog p');
      if(resetText)resetText.textContent='将清空本机消息、草稿和本机存档。服务器上的共享群、消息和广场分享不会被清除。';
      const match=/^#join=([1-9]\d{5})$/.exec(location.hash);
      if(match){history.replaceState(null,'',location.pathname);preview(match[1])}
      list(false)
    }
    window.addEventListener('hashchange',onLink);
    return {afterRender,onLink,open:()=>box.open};
  })();
