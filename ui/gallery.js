    // The site feed has its own picker: no local post, draft or file is synced.
    let galleryPosts=[],publishNonce;
    function gallery(before){
      paint('gallery','共享广场','<p>正在读取本站分享…</p>');
      return guarded(async v=>{
        const page=await request('gallery',{before});
        if(!live(v))return;
        galleryPosts=page.posts;
        const rows=page.posts.map((m,i)=>{
          const video=m.type.startsWith('video/');
          const preview=m.thumb?'<img class="site-thumb" alt="缩略图" src="data:image/jpeg;base64,'+escape(m.thumb)+'">':'';
          return '<article class="site-post"><b>'+escape(m.nick)+'</b><small>'+new Date(m.created*1000).toLocaleString()+'</small><p>'+escape(m.text)+'</p>'+
            '<div class="site-media">'+preview+button('original-'+i,(video?'▷ 加载原视频':'查看原图')+' · '+vault.bytes(m.size),'example')+'</div>'+
            (m.mine?button('unshare-'+i,'撤下分享','remove-share'):'')+'</article>'
        }).join('');
        paint('gallery','共享广场 · '+space(),'<p>本站所有能切换到此身份的用户都能查看和下载。仅显示主动分享的原件。</p><div class="scan-row">'+button('share-new','＋ 分享原件','red')+button('gallery','刷新','quiet')+'</div>'+
          (rows||'<p>这里还没有分享。</p>')+(page.posts.length===25?button('older','更早的分享','quiet'):''));
      })
    }
    function shareNew(){
      publishNonce=nonce();
      paint('share-new','分享原件','<p>将以「'+escape(nickname())+'」发布到本站的'+space()+'广场。其他站点成员可以切换身份、下载原件，文件可能含有拍摄位置。撤下无法收回已有下载。</p>'+
        '<label>选择一张图片或一段视频<input type="file" id="site-file" accept="image/jpeg,image/png,image/webp,image/heic,image/heif,.heic,.heif,video/mp4,video/webm,video/quicktime"></label>'+
        '<small>图片 64 MiB · 视频 512 MiB。中断后 24 小时内，用同一浏览器和身份重选同一文件可续传。</small>'+
        '<label>配文（选填）<textarea id="site-caption" maxlength="500" rows="3"></textarea></label>'+button('share-now','确认共享原件','red')+button('gallery','返回广场','quiet'));
    }
    async function tinyPhoto(file){
      if(!file.type.startsWith('image/'))return '';
      try{
        const bitmap=await createImageBitmap(file);
        try{
          const canvas=document.createElement('canvas');
          for(const edge of [240,144,80]){
            const scale=Math.min(1,edge/Math.max(bitmap.width,bitmap.height));
            canvas.width=Math.max(1,Math.round(bitmap.width*scale));canvas.height=Math.max(1,Math.round(bitmap.height*scale));
            canvas.getContext('2d').drawImage(bitmap,0,0,canvas.width,canvas.height);
            const jpg=canvas.toDataURL('image/jpeg',.65).split(',')[1];
            if(jpg.length<=3500)return jpg
          }
        }finally{bitmap.close()}
      }catch{}
      return ''
    }
    async function shareFile(){
      const v=version,input=$('#site-file'),caption=$('#site-caption'),file=input.files[0];
      if(!file||!(/^(image|video)\//).test(vault.mediaType(file)))return say('请先选一张图片或一段视频。');
      const post={text:caption.value,nick:nickname(),name:Array.from(file.name).slice(0,100).join(''),nonce:publishNonce};
      input.disabled=caption.disabled=true;
      try{
        const key=await vault.identify(file,n=>{if(!live(v))throw Error('已停止');say('校验原件 · '+n+'%')});
        const meta={digest:key.split(':')[1],size:file.size,type:vault.mediaType(file)};
        const {offset,chunk}=await request('stage',meta);
        for(let pos=offset;pos<file.size;pos+=chunk){
          if(!live(v))return;
          say('上传原件 · '+Math.floor(100*pos/file.size)+'%');
          await binaryRequest(true,{...meta,offset:pos},file.slice(pos,pos+chunk),'part')
        }
        if(!live(v))return;
        say('正在核对原件…');
        const thumb=await tinyPhoto(file);
        if(!live(v))return;
        await request('share',{...meta,...post,thumb});
        if(live(v))await gallery()
      }catch(e){if(live(v))say((e.message||'连接中断')+' 可重新点确认续传。')}
      finally{input.disabled=caption.disabled=false}
    }
    async function fetchOriginal(btn,m){
      const v=version,parts=[],label=btn.textContent;
      try{
        for(let offset=0;offset<m.size;){
          if(!live(v))return;
          btn.textContent='正在获取 · '+Math.floor(100*offset/m.size)+'%';
          const piece=await binaryRequest(false,{id:m.id,offset},null,'fetch');
          if(!piece.size||offset+piece.size>m.size)throw Error('文件长度不符。');
          parts.push(piece);offset+=piece.size
        }
        const blob=new Blob(parts,{type:m.type});
        if(await vault.digest(blob)!==m.digest)throw Error('文件校验失败，请重新获取。');
        if(!live(v))return;
        const url=URL.createObjectURL(blob);remoteURLs.push(url);
        const video=m.type.startsWith('video/'),node=document.createElement(video?'video':'img');
        if(video){node.controls=true;node.playsInline=true}else node.alt=m.name;
        node.onerror=()=>{node.replaceWith(document.createTextNode('当前设备无法预览，可下载原件。'))};
        node.src=url;
        const link=document.createElement('a');link.href=url;link.download=m.name.replace(/[^a-zA-Z0-9_.一-龥-]/gu,'_');
        const ext='.'+vault.formats[m.type];
        if(!link.download.toLowerCase().endsWith(ext)&&!(ext==='.jpg'&&/\.jpeg$/i.test(link.download)))link.download+=ext;
        link.textContent=(video?'下载原视频':'下载原图')+' · '+vault.bytes(blob.size);
        btn.parentElement.replaceChildren(node,link);
        if(video)node.play().catch(()=>{});
        else {node.style.cursor='zoom-in';node.onclick=()=>vault.showPhoto(link,m.size)}
      }finally{btn.textContent=label}
    }
