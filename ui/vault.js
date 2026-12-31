  // The bridge gives Rust reference strings only. Blob bytes stay outside Wasm
  // memory, the HTML tree and the text snapshot.
  const vault=(()=>{
    const panel=$('#vault-panel'), MiB=1024*1024, maxFile=16*MiB;
    const formats={'image/jpeg':'jpg','image/png':'png','image/webp':'webp','image/heic':'heic','image/heif':'heif','video/mp4':'mp4','video/webm':'webm','video/quicktime':'mov','application/pdf':'pdf','text/plain':'txt'};
    const escape=s=>String(s).replace(/[&<>"']/g,c=>({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;',"'":'&#39;'}[c]));
    const bytes=n=>n<1024?n+' B':n<MiB?(n/1024).toFixed(1)+' KiB':(n/MiB).toFixed(2)+' MiB';
    const button=(op,label,cls='')=>'<button type="button" data-vault="'+op+'" class="'+cls+'">'+label+'</button>';
    const ref=s=>{const [,id,size,type]=s.split(':');return {id,size:Number(size),type}};
    const safeName=s=>String(s).replace(/[\\/\x00-\x1f\x7f]/g,'_').slice(0,100);
    const plain=s=>s.replace(/\\([nrt\\])/g,(_,ch)=>({n:'\n',r:'\r',t:'\t','\\':'\\'}[ch]));
    const tick=()=>Date.now();
    const defaults=()=>({limit:500,days:7});
    let prefs=defaults(),database,persistent=false,session=0,lock=Promise.resolve();
    let memory=new Map(),cached=new Map(),reader,urls=[],archiveUrls=[];
    const dbname='ihw-files-v1'+(location.protocol==='file:'?':'+location.pathname:'');
    const serial=fn=>{const next=lock.then(fn,fn);lock=next.catch(()=>{});return next};
    function openDB(){
      return database??=new Promise((resolve,reject)=>{
        const req=indexedDB.open(dbname,1);
        req.onupgradeneeded=()=>{for(const s of ['original','cache','settings'])req.result.createObjectStore(s)};
        req.onsuccess=()=>resolve(req.result);
        req.onerror=()=>reject(req.error)
      });
    }
    async function transaction(name,op){
      const db=await openDB();
      return new Promise((resolve,reject)=>{
        const t=db.transaction(name,'readwrite'),store=t.objectStore(name);
        t.onabort=()=>reject(t.error);t.onerror=()=>reject(t.error);
        try{
          const req=op(store);
          t.oncomplete=()=>resolve(req?.result);
        }catch(e){t.abort();reject(e)}
      });
    }
    const get=(id)=>persistent?transaction('original',s=>s.get(id)):Promise.resolve(memory.get(id));
    const originals=async()=>new Map((persistent?await transaction('original',s=>s.getAll()):[...memory.values()]).map(r=>[r.id,r]));
    const cacheList=async()=>persistent?transaction('cache',s=>s.getAll()):[...cached.values()];
    async function putOriginal(id,file){
      if(persistent){
        await transaction('original',s=>{
          const q=s.getKey(id);
          q.onsuccess=()=>{if(q.result===undefined)s.add({id,blob:file},id)}
        });
      }else if(!memory.has(id))memory.set(id,{id,blob:file})
    }
    // Bound temporary buffers even when reading large camera files or ZIP members.
    async function digest(blob,progress){
      const hash=sha256.create(),step=2*MiB;
      for(let at=0;at<blob.size;at+=step){
        hash.update(await blob.slice(at,at+step).arrayBuffer());
        progress?.(Math.min(100,Math.floor(100*(at+step)/blob.size)));
      }
      return hash.hex()
    }
    function mediaType(file){
      if(!file.type||file.type==='application/octet-stream'){
        const ext=file.name?.split('.').pop()?.toLowerCase();
        if(ext==='heic'||ext==='heif')return 'image/'+ext;
      }
      return file.type
    }
    async function identify(file,progress){
      const type=mediaType(file);
      write(type);
      const cap=engine.attachment_limit()/MiB;
      if(!file.size||!Object.hasOwn(formats,type))throw Error('请选择非空的 JPG、PNG、WebP、HEIC、HEIF、MP4、MOV、WebM、PDF 或 TXT。');
      if(file.size>cap*MiB)throw Error('这类文件最大 '+cap+' MiB。请选择较小的原件。');
      return 'media1:'+await digest(file,progress)+':'+file.size+':'+type;
    }
    function inventory(exporting=false){
      const lines=read(engine.inventory(Number(exporting))).trimEnd().split('\n');
      const rooms=new Map(),files=[],messages=[],legacy=[];
      for(const line of lines){
        const [kind,where,pos,a,b,c,d]=line.split('\t');
        if(kind==='R')rooms.set(where,{where,work:Number(pos),name:plain(c),size:Number(b),target:a==='1',notice:plain(d),group:line.endsWith('\t1')});
        if(kind==='P'){
          const key='board'+a;
          if(!rooms.has(key))rooms.set(key,{where:'board',work:Number(a),name:'聊天广场',size:0});
          rooms.get(key).size+=Number(b);
        }
        if(kind==='T')messages.push({where,pos,at:Number(a),kind:b,text:plain(c),author:d?plain(d):undefined});
        if(kind==='F'){
          if(c.startsWith('data:'))legacy.push(c);
          else files.push({where,pos,work:Number(a),name:plain(b),key:c,...ref(c)});
        }
      }
      return {rooms:[...rooms.values()],files,messages,legacy};
    }
    async function setup(){
      if(saved){
        await openDB();
        persistent=true;
        const options=await transaction('settings',s=>s.get('prefs'));
        if(options && [0,1,50,500,1024,2048].includes(options.limit)&&[1,7,30].includes(options.days))prefs=options;
      }
      // Upgrade the old inline files before writing a smaller snapshot. If a
      // write fails the old text has not yet been replaced.
      const old=new Set(inventory().legacy);
      for(const uri of old){
        const [prefix,b64]=uri.split(',');
        const data=Uint8Array.from(atob(b64),c=>c.charCodeAt(0));
        const blob=new Blob([data],{type:prefix.slice(5,-7)});
        const descriptor=await identify(blob);
        await putOriginal(ref(descriptor).id,blob);
        write(uri+'\n'+descriptor);
        if(!engine.migrate_media())throw Error('旧版附件仍保留在原存档。');
      }
      await purge();
    }
    async function changeSaving(on,reset=false){
      session++;
      return serial(async()=>{
        if(on){
          await openDB();
          await transaction('original',s=>{for(const record of memory.values())s.put(record,record.id)});
          await transaction('settings',s=>s.put(prefs,'prefs'));
          memory.clear();cached.clear();persistent=true;
        }else{
          if(persistent){
            if(!reset)memory=await originals();
            const db=await openDB();
            await new Promise((resolve,reject)=>{
              const t=db.transaction(['original','cache','settings'],'readwrite');
              t.oncomplete=()=>resolve();t.onabort=()=>reject(t.error);
              for(const table of ['original','cache','settings'])t.objectStore(table).clear()
            });
          }
          persistent=false;cached.clear();
          if(reset){memory.clear();prefs=defaults()}
        }
      });
    }
    // Cache contains derivatives and explicitly downloaded group files only.
    // Originals are unreachable from the Rust eviction plan.
    async function eraseCache(ids){
      if(!ids.length)return;
      if(persistent)await transaction('cache',s=>{for(const id of ids)s.delete(id)});
      else for(const id of ids)cached.delete(id);
    }
    async function purge(){
      const rows=await cacheList();if(!rows.length)return;
      write(rows.map(r=>r.last+':'+r.blob.size).join('\n'));
      const list=read(engine.cache_plan(tick(),prefs.days*86400000,prefs.limit*MiB));
      if(list)await eraseCache(list.split(',').map(i=>rows[Number(i)].key))
    }
    const rawCache=k=>persistent?transaction('cache',s=>s.get(k)):Promise.resolve(cached.get(k));
    async function recordCache(k,blob,scope){
      if(!prefs.limit||blob.size>prefs.limit*MiB)return;
      const item={key:k,blob,last:tick(),scope};
      if(persistent)await transaction('cache',s=>s.put(item,k));else cached.set(k,item);
      await purge()
    }
    const remember=(k,blob,scope='')=>serial(()=>recordCache(k,blob,scope)).catch(()=>{});
    async function recall(k){
      const r=await rawCache(k);
      if(!r||r.last+prefs.days*86400000<=tick()||r.blob.size>prefs.limit*MiB)return null;
      await remember(k,r.blob,r.scope);return r.blob
    }
    let lastPurge=tick();
    function sweep(){
      if(tick()-lastPurge>=60000){lastPurge=tick();serial(purge).catch(()=>{})}
    }
    setInterval(sweep,60000);
    document.addEventListener('visibilitychange',()=>{if(!document.hidden)sweep()});
    function url(blob,arr=urls){const u=URL.createObjectURL(blob);arr.push(u);return u}
    function revoke(arr){for(const u of arr)URL.revokeObjectURL(u);arr.length=0}
    function before(){reader?.disconnect();revoke(urls)}
    const previews=new Map();
    function thumbnail(blob,id){
      if(!previews.has(id))previews.set(id,makeThumbnail(blob,id).finally(()=>previews.delete(id)));
      return previews.get(id)
    }
    async function makeThumbnail(blob,id){
      const started=session;
      const k='thumb:'+id,hit=await recall(k);
      if(hit)return hit;
      if(blob.size<16384)return blob;
      const img=await createImageBitmap(blob);
      try{
        const c=document.createElement('canvas'),scale=Math.min(1,520/Math.max(img.width,img.height));
        c.width=Math.max(1,Math.round(img.width*scale));c.height=Math.max(1,Math.round(img.height*scale));
        c.getContext('2d').drawImage(img,0,0,c.width,c.height);
        const small=await new Promise(resolve=>c.toBlob(resolve,'image/webp',0.76));
        if(!small||small.size>=blob.size)return blob;
        if(started===session)await remember(k,small);return small
      }finally{img.close()}
    }
    async function populate(card,load=false){
      const {id,size,type}=ref(card.dataset.media);
      const area=card.querySelector('.media-body'),tools=card.querySelector('.media-actions');
      const video=type.startsWith('video/'),photo=type.startsWith('image/');
      const record=await get(id);
      if(!card.isConnected)return;
      if(!record){area.textContent='原件不在本机，可从归档恢复。';return}
      const original=record.blob.slice(0,size,type);
      if(!load){
        const a=document.createElement('a');a.download=safeName(card.dataset.file);a.href=url(original);
        a.textContent=photo?'下载原图':video?'下载原视频':'下载';tools.append(a)
      }
      if(video&&!load){
        area.innerHTML=button('video','▷ 播放原视频 · '+bytes(size),'file-play');return
      }
      if(photo){
        let thumb;
        try{thumb=await thumbnail(original,id)}catch{thumb=original}
        if(!card.isConnected)return;
        const img=new Image();img.alt=card.dataset.file;img.className='square-photo';img.src=url(thumb);
        area.innerHTML=button('full','', 'open-photo');
        const preview=area.firstChild;
        img.onerror=()=>{area.textContent='当前设备无法预览，可下载原图。'};
        preview.setAttribute('aria-label','查看原图');preview.append(img);
        preview.insertAdjacentHTML('beforeend','<span>查看原图</span>')
      }else if(video){
        const player=document.createElement('video');
        player.controls=true;player.playsInline=true;player.src=url(original);area.replaceChildren(player);
        player.addEventListener('loadedmetadata',()=>{tools.querySelector('small').textContent=player.videoWidth+' × '+player.videoHeight+' · '+bytes(size)});
        player.addEventListener('error',()=>{area.textContent='当前设备无法播放此格式，可下载原视频。'});
        player.play().catch(()=>{})
      }

    }
    function showPhoto(a,size){
      open('原图','<div class="hd-zoom"><img alt=""></div><div class="vault-actions"><small>加载原图…</small></div>');
      const img=panel.querySelector('img'),details=panel.querySelector('small');
      details.after(a.cloneNode(true));
      img.onload=()=>{details.textContent=img.naturalWidth+' × '+img.naturalHeight+' · '+bytes(size)};
      img.onerror=()=>{details.textContent='无法预览，可下载原图。'};
      img.src=a.href;img.alt=a.download;
      img.onclick=()=>img.classList.toggle('actual');
      details.parentElement.querySelector('a').className='red';
    }
    function paintFiles(){
      reader=new IntersectionObserver(items=>{
        for(const e of items)if(e.isIntersecting){
          reader.unobserve(e.target);populate(e.target).catch(()=>warn('附件暂时无法读取。'))
        }
      });
      for(const el of document.querySelectorAll('.media-card')){
        const tools=el.querySelector('.media-actions'),meta=ref(el.dataset.media);
        tools.querySelector('strong').title=el.dataset.file;
        if(!tools.querySelector('[data-act]'))tools.insertAdjacentHTML('beforeend',button('forward','转发'));
        tools.querySelector('strong').insertAdjacentHTML('afterend','<small>'+bytes(meta.size)+'</small>');
        reader.observe(el)
      }
    }
    function bind(target,name,key){
      write(target+'\n'+name+'\n'+key);
      return engine.bind_file()===1
    }
    async function attach(file,input){
      if(!file)return;
      const version=session,target=input.dataset.room??'post';
      const name=safeName(file.name);
      const form=input.closest('form, .forum-modal');
      if(!form||form.dataset.busy)return;
      form.dataset.busy='true';form.setAttribute('aria-busy','true');input.disabled=true;
      try{
        const status=document.createElement('span');
        status.setAttribute('role','status');status.className='check-hd';form.append(status);
        let key;
        try{key=await identify(file,n=>status.textContent='正在校验原件 · '+n+'%')}
        finally{status.remove()}
        if(version!==session||!input.isConnected)return warn('页面已切换，请重新选择附件。');
        await serial(async()=>{
          if(version!==session||!input.isConnected)return;
          // Slice strips unneeded file metadata and decouples the stored blob from the picker.
          await putOriginal(ref(key).id,file.slice(0,file.size,ref(key).type));
          if(version!==session||!input.isConnected)return warn('页面已切换，请重新选择附件。');
          if(!bind(target,name,key))return warn('当前会话无法添加此附件。');
          dispatch('attached')
        })
      }catch(e){warn(e.name==='QuotaExceededError'?'存储空间不足，原消息未改动。':e.message||'无法保存附件。')}
      finally{delete form.dataset.busy;form.removeAttribute('aria-busy');input.disabled=false;input.value=''}
    }
    function open(title,body){
      panel.innerHTML='<div class="heading"><h3>'+title+'</h3>'+button('close','×','vault-close')+'</div>'+body;
      panel.querySelector('.vault-close').setAttribute('aria-label','关闭');
      if(!panel.open)panel.showModal();
      panel.scrollTop=0
    }
    let forwarding;
    function forward(card){
      forwarding={key:card.dataset.media,name:card.dataset.file};
      const options=inventory().rooms.filter(r=>r.work===engine.identity()&&r.target);
      open('转发附件','<p>只带上文件，不附带聊天记录。选择会话后先放入草稿。</p>'+(options.map(r=>button('to-'+r.where,escape(r.name)+' <small>'+(r.group?'群聊':'个人')+'</small>','target')).join('')||'暂无可用的会话'))
    }
    function sendTo(target){
      if(!forwarding)return;
      write(field()?.value||'');engine.capture_draft();
      if(bind(target,forwarding.name,forwarding.key)){
        panel.close();dispatch('media-open-'+target)
      }else warn('请重新选择会话。')
    }
    async function measure(){
      await lock;
      const inv=inventory(),raw=await originals(),cache=await cacheList();
      const sum=rows=>[...rows].reduce((n,r)=>n+r.blob.size,0);
      const total=sum(raw.values()),temporary=sum(cache);
      const active=engine.identity(),dedup=new Set();
      let repeated=0;
      for(const f of inv.files){
        if(!raw.has(f.id))continue;
        if(dedup.has(f.id))repeated+=f.size;
        dedup.add(f.id)
      }
      const rooms=inv.rooms.filter(r=>r.work===active).map(r=>{
        const all=inv.files.filter(f=>f.work===active&&f.where===r.where);
        const ids=new Set(all.map(f=>f.id));
        const size=[...ids].reduce((n,id)=>n+(raw.get(id)?.blob.size||0),0);
        return {...r,media:size,links:all.length,footprint:size+r.size}
      }).sort((a,b)=>b.footprint-a.footprint);
      const snapshot=persistent?new Blob([localStorage.getItem(key)||'']).size:0;
      const orphan=[...raw.values()].filter(r=>!dedup.has(r.id));
      return {inv,raw,cache,total,temporary,snapshot,repeated,rooms,orphan,unused:sum(orphan)}
    }
    function option(list,current,unit){
      return list.map(n=>'<option value="'+n+'" '+(current===n?'selected':'')+'>'+(n===0?'不保留':n>=1024?n/1024+' GiB':n+' '+unit)+'</option>').join('')
    }
    async function dashboard(){
      const v=await measure(),space=engine.identity()?'工作':'生活';
      const total=v.total+v.temporary+v.snapshot;
      const lines=v.rooms.map(r=>'<div class="vault-line"><div><b>'+escape(r.name)+'</b><small>文字 '+bytes(r.size)+' · '+r.links+' 处附件引用</small></div><strong>'+bytes(r.footprint)+'</strong>'+button('export-'+r.where,'归档')+'</div>').join('');
      open('存储空间与归档',`<section class="vault-summary"><small>${persistent?'本机存档与附件':'仅本页 · 未开启本机保存'} · 两个身份合计</small>
        <strong>${bytes(total)}</strong><div class="usage"><span>原件 <b>${bytes(v.total)}</b></span><span>缓存 <b>${bytes(v.temporary)}</b></span><span>存档 <b>${bytes(v.snapshot)}</b></span></div></section>
        <p>相同内容只存一份 · ${v.raw.size} 份原件 · 已避免重复保存 ${bytes(v.repeated)}。按文件字节和存档 UTF-8 大小统计，不含浏览器内部开销。</p>
        <div class="cache-settings"><label>缓存上限<select id="cache-max">${option([0,1,50,500,1024,2048],prefs.limit,'MiB')}</select></label>
        <label>闲置后自动清理<select id="cache-days">${option([1,7,30],prefs.days,'天')}</select></label></div>
        <p>只淘汰缩略图和按需下载的共享群副本。不会自动删除本机原件。到期后在页面运行或下次打开时清理。</p>
        <div class="vault-actions">${button('settings','应用设置')}${button('preview','预览清理','red')}</div>
        <h4>${space}号 · 会话与广场</h4>
        <p>各行统计正文与本机附件，同一文件在同一行只计算一次。跨会话引用会分别列出，不能直接相加。未接收的来信不展示。</p>
        ${lines}<div id="remote-cache-info"></div>
        <h4>带走自己的资料</h4>
        <p>归档包含当前身份已接收的本机消息、帖子与附件。ZIP 未加密，请保存到可信目录。草稿、待发送内容和服务器消息不在其中。</p>
        <div class="vault-actions">${button('export-all','导出当前身份 ZIP','red')}<label class="import-archive">校验 / 恢复<input id="archive-input" type="file" accept=".zip"></label></div>`);
      const groups=new Map();
      for(const r of v.cache)if(r.scope?.startsWith(engine.identity()+':'))groups.set(r.scope,(groups.get(r.scope)||0)+r.blob.size);
      if(groups.size)$('#remote-cache-info').innerHTML='<h4>共享群下载缓存</h4>'+[...groups].map(([id,size])=>'<p>群号 '+escape(id.slice(2))+' · '+bytes(size)+'</p>').join('');
    }
    async function preview(){
      const {temporary,cache,unused,orphan}=await measure();
      open('清理前确认',`<p>下列统计为本应用的两种身份合计。聊天、帖子及它们正在使用的本机原件都会保留。</p>
      <label class="clean-choice"><input type="checkbox" id="clear-cache" ${temporary?'checked':'disabled'}> 缩略图和下载缓存 · ${cache.length} 项 · ${bytes(temporary)}</label>
      <label class="clean-choice"><input type="checkbox" id="clear-unused" ${unused?'':'disabled'}> 无引用文件 · ${orphan.length} 项 · ${bytes(unused)}</label>
      <p>无引用文件可能来自放弃的草稿，仅当你勾选后才会清除。共享群到期后，已清的副本可能无法再次下载。</p>
      <div class="vault-actions">${button('dashboard','取消')}${button('clear','确认清理','red')}</div>`);
      const update=()=>{const n=($('#clear-cache').checked?temporary:0)+($('#clear-unused').checked?unused:0);
        const ok=panel.querySelector('[data-vault=clear]');ok.textContent='确认清理 '+bytes(n);ok.disabled=!n};
      panel.onchange=update;update();
      approved={cache,orphan};
    }
    let approved;
    async function clear(){
      const a=approved;approved=null;
      const v=await measure();
      const ids=$('#clear-unused').checked?v.orphan.filter(r=>a.orphan.some(o=>o.id===r.id)).map(r=>r.id):[];
      if($('#clear-cache').checked)await eraseCache(a.cache.map(r=>r.key));
      if(ids.length)await dropOriginals(ids);
      await dashboard();warn('已清理选中的项目')
    }
    // Portable ZIP (STORE). Use slices of the original Blobs rather than
    // buffering all files as arrays. Only the central directory stays in JS.
    const enc=new TextEncoder();
    const crcTable=Uint32Array.from({length:256},(_,n)=>{
      for(let i=0;i<8;i++)n=n&1?0xedb88320^(n>>>1):n>>>1;return n
    });
    async function crc(blob){
      let n=0xffffffff;
      for(let i=0;i<blob.size;i+=MiB){
        const chunk=new Uint8Array(await blob.slice(i,i+MiB).arrayBuffer());
        for(const b of chunk)n=crcTable[(n^b)&255]^(n>>>8)
      }
      return (n^0xffffffff)>>>0;
    }
    async function zip(entries){
      let pos=0,len=0;const parts=[],directory=[];
      if(entries.size>65534)throw Error('文件过多，请按会话分开导出。');
      for(const [path,blob] of entries){
        const name=enc.encode(path),checksum=await crc(blob);
        const local=new DataView(new ArrayBuffer(30)),central=new DataView(new ArrayBuffer(46));
        local.setUint32(0,0x04034b50,true);central.setUint32(0,0x02014b50,true);central.setUint16(4,20,true);
        for(const [v,k] of [[local,0],[central,2]]){
          v.setUint16(4+k,20,true);v.setUint16(6+k,2048,true);v.setUint16(12+k,33,true);
          v.setUint32(14+k,checksum,true);v.setUint32(18+k,blob.size,true);v.setUint32(22+k,blob.size,true);v.setUint16(26+k,name.length,true)
        }
        central.setUint32(42,pos,true);
        parts.push(local,name,blob);directory.push(central,name);
        pos+=30+name.length+blob.size;len+=46+name.length;
        if(pos+len>0xffffff00)throw Error('归档过大，请分会话保存。')
      }
      const end=new DataView(new ArrayBuffer(22));
      end.setUint32(0,0x06054b50,true);end.setUint16(8,entries.size,true);end.setUint16(10,entries.size,true);
      end.setUint32(12,len,true);end.setUint32(16,pos,true);
      return new Blob([...parts,...directory,end],{type:'application/zip'})
    }
    function filePath(f){return 'files/'+f.id+'.'+formats[f.type]}
    async function backup(where){
      const inv=inventory(true), included=r=>where==='all'||where===r.where;
      const rooms=inv.rooms.filter(included),files=inv.files.filter(included),messages=inv.messages.filter(included);
      if(!rooms.length)throw Error('当前没有可归档内容。');
      const identity=engine.identity()?'工作':'生活';
      const entries=new Map(),text=[],index=new Map();
      for(const f of files){
        const path=entries.has(f.id)?entries.get(f.id).path:filePath(f);
        if(!entries.has(f.id)){
          const r=await get(f.id);
          if(!r)throw Error('部分附件已移至归档或缺失。请先恢复原件再完整导出。');
          if(await digest(r.blob)!==f.id)throw Error('附件校验失败，未导出。');
          entries.set(f.id,{path,blob:r.blob})
        }
        f.path=path;index.set(f.where+':'+f.pos,f)
      }
      for(const r of rooms){
        text.push('【'+r.name+'】',r.notice||'');
        for(const msg of messages.filter(m=>m.where===r.where)){
          const name=msg.author||({1:'我',2:'橘猫AI助手',4:'系统',5:'橘猫AI助手',post:'帖子',reply:'回复'})[msg.kind]||r.name;
          text.push((msg.at>0?new Date(msg.at*1000).toISOString().slice(0,19).replace('T',' ')+' ':'')+name+'　'+msg.text);
          const f=index.get(r.where+':'+msg.pos);
          if(msg.kind!=='reply'&&f)text.push('附件 '+f.name+' → '+f.path)
        }
        text.push('')
      }
      const head=new Map([['manifest.json',new Blob([JSON.stringify({format:'ihw-v1',identity,rooms,messages,files},null,2)])],['messages.txt',new Blob([text.join('\n')])]]);
      for(const {path,blob} of entries.values())head.set(path,blob);
      const data=await zip(head);
      if(!panel.open)return;
      const name='IHW-'+identity+'-'+(where==='all'?'全部':safeName(rooms[0].name))+'-'+new Date().toISOString().slice(0,10)+'.zip';
      const href=url(data,archiveUrls);
      open('归档已生成','<p>'+rooms.length+' 项 · '+messages.length+' 条记录 · '+entries.size+' 个原文件 · '+bytes(data.size)+'</p><p>下载 ZIP 后，可保存到电脑、已挂载的 NAS 或个人云盘目录。请确认备份安全，归档未加密。</p><a class="red download-zip" href="'+href+'" download="'+escape(name)+'">下载 ZIP</a><p>没有删除本机内容。保存后，从「校验 / 恢复」重新选择这份 ZIP，可释放有备份的原件或恢复缺失的附件。</p>'+button('dashboard','返回存储空间'))
    }
    // Only read the uncompressed records we write. No paths are extracted and
    // a filename alone is never accepted as evidence of an intact backup.
    async function verified(zipFile){
      const known=new Map(inventory(true).files.map(f=>[f.id,f]));
      const matches=new Map();
      const readAt=async(pos,n)=>new DataView(await zipFile.slice(pos,pos+n).arrayBuffer());
      if(zipFile.size<52)throw Error('请选择此应用导出的 ZIP。');
      const end=await readAt(zipFile.size-22,22);
      if(end.getUint32(0,true)!==0x06054b50)throw Error('归档不完整，未改动文件。');
      const count=end.getUint16(10,true),offset=end.getUint32(16,true);
      if(offset+end.getUint32(12,true)!==zipFile.size-22||end.getUint16(20,true)!==0)throw Error('归档目录损坏。');
      let pos=0,directory=offset;
      for(let i=0;i<count;i++){
        const v=await readAt(pos,30);
        if(v.byteLength!==30||v.getUint32(0,true)!==0x04034b50||v.getUint16(8,true)!==0)throw Error('不支持这种归档格式。');
        const n=v.getUint16(26,true),size=v.getUint32(18,true);
        if(n>160||v.getUint16(28,true)!==0||size>512*MiB||pos+30+n+size>offset)throw Error('归档内容无效。');
        const path=decode.decode(await zipFile.slice(pos+30,pos+30+n).arrayBuffer());
        if(!i&&path!=='manifest.json')throw Error('需要本应用导出的 ZIP。');
        const central=await readAt(directory,46+n);
        if(central.byteLength!==46+n||central.getUint32(0,true)!==0x02014b50||
          central.getUint16(10,true)!==0||central.getUint32(42,true)!==pos||
          central.getUint16(28,true)!==n||central.getUint32(20,true)!==size||
          central.getUint32(24,true)!==size||central.getUint32(16,true)!==v.getUint32(14,true)||
          decode.decode(new Uint8Array(central.buffer,46))!==path)throw Error('归档目录校验失败。');
        directory+=46+n;
        pos+=30+n;
        const blob=zipFile.slice(pos,pos+size);pos+=size;
        if(await crc(blob)!==v.getUint32(14,true))throw Error('归档校验失败，请重新选择。');
        const entry=/^files\/([0-9a-f]{64})\.[a-z0-9]+$/.exec(path);
        const f=entry&&known.get(entry[1]);
        if(f){
          if(f.size!==size||await digest(blob)!==f.id)throw Error('附件与本机记录不匹配，已停止。');
          matches.set(f.id,blob)
        }
      }
      if(pos!==offset||directory!==zipFile.size-22||!matches.size)throw Error('未找到与当前身份匹配的附件。');
      return matches
    }
    function available(matches){
      const space=engine.identity(),all=inventory().files;
      return [...matches.keys()].filter(id=>all.some(f=>f.id===id)&&!all.some(f=>f.id===id&&(f.work!==space||f.pos==='draft')))
    }
    async function verifyPanel(file){
      open('正在核对文件','<p>逐个比对归档中的附件与本机内容…</p>');
      const matches=await verified(file);
      if(!panel.open)return;
      const locals=await originals(),ids=available(matches).filter(id=>locals.has(id));
      const missing=[...matches.keys()].filter(id=>!locals.has(id));
      approved={file,ids,missing};
      const n=ids.reduce((sum,id)=>sum+matches.get(id).size,0);
      open('归档校验通过','<p>已核对 '+matches.size+' 个原件。可恢复 '+missing.length+' 个缺失文件。只恢复与现有记录匹配的附件，不导入或覆盖聊天文字。</p>'+
        (missing.length?button('recover','恢复缺失附件','red'):'')+
        (n?'<p>有 '+ids.length+' 个附件已在这份 ZIP 中核实。释放后仍保留消息和文件名，再次查看原件需要这份 ZIP。草稿和其他身份也在使用的文件不参与。</p>'+button('release','预览释放 '+bytes(n),'danger'):'')+button('dashboard','返回存储空间'))
    }
    async function dropOriginals(ids){
      if(persistent){
        if(savingFailed||localStorage.getItem(key)!==read(engine.snapshot()))throw Error('本机存档有变化，请重新打开后再清理。');
        await transaction('original',s=>{for(const id of ids)s.delete(id)});
      }else for(const id of ids)memory.delete(id);
      await eraseCache(ids.map(id=>'thumb:'+id))
    }
    async function modifyBackup(recover){
      const plan=approved, matches=await verified(plan.file);
      if(!panel.open||approved!==plan)return;
      await serial(async()=>{
        if(recover){
          for(const id of plan.missing)if(matches.has(id))await putOriginal(id,matches.get(id))
        }else{
          const safe=available(matches);
          await dropOriginals(plan.ids.filter(id=>safe.includes(id)))
        }
      });
      approved=null;await dashboard();warn(recover?'已恢复附件':'已释放有备份的附件，聊天仍保留。')
    }
    function failed(e){
      if(panel.open)open('未完成','<p>'+escape(e.message)+'</p>'+button('dashboard','返回存储空间'));
      else warn(e.message)
    }
    panel.addEventListener('close',()=>{if(!panel.open){approved=null;forwarding=null;panel.onchange=null;panel.replaceChildren();revoke(archiveUrls)}});
    panel.addEventListener('change',e=>{
      if(e.target.id==='archive-input'&&e.target.files[0])verifyPanel(e.target.files[0]).catch(failed)
    });
    document.addEventListener('click',async e=>{
      const el=e.target.closest('[data-vault]');if(!el||el.disabled)return;
      const cmd=el.dataset.vault,card=el.closest('.media-card');
      el.disabled=true;
      try{
        if(cmd==='close'){panel.close();return}
        if(cmd==='forward')return forward(card);
        if(cmd==='full')return showPhoto(card.querySelector('a[download]'),ref(card.dataset.media).size);
        if(cmd==='video')return await populate(card,true);
        if(cmd.startsWith('to-'))return sendTo(cmd.slice(3));
        if(cmd.startsWith('export-')){el.textContent='正在归档…';return await backup(cmd.slice(7))}
        panel.onchange=null;
        if(cmd==='preview')return await preview();
        if(cmd==='clear')return await clear();
        if(cmd==='release'){
          return open('确认释放本机原件？','<p>请确认 ZIP 已在电脑、NAS 或云盘上妥善保存。下一步将删除本应用内已核实的 '+approved.ids.length+' 份原件。源相册和外部文件不受影响。</p><div class="vault-actions">'+button('dashboard','取消')+button('confirm-release','已保管 ZIP，确认释放','danger')+'</div>')
        }
        if(cmd==='confirm-release'||cmd==='recover')return await modifyBackup(cmd==='recover');
        if(cmd==='settings'){
          prefs={limit:Number($('#cache-max').value),days:Number($('#cache-days').value)};
          if(persistent)await transaction('settings',s=>s.put(prefs,'prefs'));
          await serial(purge);
        }
        await dashboard()
      }catch(e){failed(e)}
      finally{el.disabled=false}
    });
    return {setup,before,showPhoto,paintFiles,attach,dashboard:()=>dashboard().catch(failed),changeSaving,formats,mediaType,maxFile,identify,digest,recall,remember,bytes,open:()=>panel.open}
  })();
