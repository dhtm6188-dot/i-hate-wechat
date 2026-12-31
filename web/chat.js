'use strict'
const $ = id => document.getElementById(id)
const input = $('message-input'),
  modal = $('dialog')
const mark = '<img class="mark" alt="" src="./cat.webp">'
const esc = v => String(v ?? '').replaceAll('&', '&amp;').replaceAll('<', '&lt;').replaceAll('>', '&gt;').replaceAll('"', '&quot;')
const button = (action, label, cls = '') => `<button type="button" data-action="${esc(action)}" class="${cls}">${esc(label)}</button>`
const key = () => crypto.randomUUID()
const time = t => new Date(t * 1000).toLocaleTimeString('zh-CN', {
  hour: '2-digit',
  minute: '2-digit'
})
const avatar = name => `<span class="avatar">${esc([...name][0])}</span>`
const mention = /(?:^|[^a-zA-Z0-9_@])[@＠](?:橘猫(?:同学)?|AI\s*助手|助手)(?=$|[^a-zA-Z0-9_])/iu
modal.addEventListener('close', () => {
  if (!modal.open) modal.replaceChildren()
})
const styles = {
  lively: ['活泼', '今天的快乐任务：去没走过的街角买瓶汽水，给晚霞起个名字！'],
  precise: ['严谨', '如果只剩半小时，可以散步 20 分钟，再留 10 分钟回家。下雨的话就改在室内。'],
  warm: ['温柔', '如果有点累，就沿着熟悉的小路走一会儿吧。想停下来的时候，随时可以回家。'],
  brief: ['简洁', '散步二十分钟，顺路买点喜欢的。']
}
const styleName = id => styles[id]?.[0] || '活泼'
$('begin').onclick = () => {
  $('login').classList.add('entering');
  $('loginID').focus()
}
$('return').onclick = () => $('login').classList.remove('entering')
let applied = 0
let token = sessionStorage.getItem('ihw-session'),
  register = true,
  info, room = null,
  tab = 'direct',
  serial = 0,
  menu = null,
  version = '',
  toastTimer
const drafts = new Map(),
  sending = new Set(),
  keys = new Map()
const current = () => info?.rooms.find(r => r.id === room)
const status = (text) => {
  clearTimeout(toastTimer)
  $('toast').textContent = text
  $('toast').hidden = false
  toastTimer = setTimeout(() => $('toast').hidden = true, 3000)
}

function fail(e) {
  const box = modal.open ? modal.querySelector('.error') : !token ? document.querySelector('#gate .error') : null
  if (box) {
    box.classList.remove('success');
    box.textContent = e.message
  } else status(e.message)
}
async function api(route, data = {}) {
  let res
  const controller = new AbortController()
  if (route === 'changes') changes = controller
  const timer = setTimeout(() => controller.abort(), route === 'changes' ? 30000 : route === 'settings' ? 49000 : 15000)
  try {
    res = await fetch('./api/' + route, {
      signal: controller.signal,
      method: 'POST',
      headers: {
        'Content-Type': 'application/json',
        'Authorization': 'Bearer ' + (token || '')
      },
      body: JSON.stringify(data)
    })
  } catch {
    throw Error(route === 'send' ? '尚未收到保存确认。重试原消息不会重复发送。' : '连接中断，请稍后重试。')
  } finally {
    clearTimeout(timer)
  }
  if (res.status === 401) {
    sessionStorage.removeItem('ihw-session');
    location.reload();
    throw Error('登录已过期')
  }
  const result = await res.json()
  if (!res.ok) throw Error(result.error || '操作未完成')
  return result
}

function dialog(title, html) {
  modal.innerHTML = `<div class="dialogHead"><h2 id="heading">${esc(title)}</h2>${button('close','×')}</div>${html}<div role="alert" class="error"></div>`
  if (!modal.open) modal.showModal()
}

function busyToggle(on) {
  $('gate').querySelectorAll('button').forEach(b => b.disabled = on)
}
$('mode').onclick = () => {
  register = !register
  $('welcome').textContent = register ? '认识一下吧' : '欢迎回来'
  $('nickLabel').hidden = !register
  $('codeLabel').hidden = !register || location.protocol !== 'https:'
  $('nickname').required = register
  $('enter').textContent = register ? '注册并进入' : '登录'
  $('mode').textContent = register ? '已有账号？登录' : '创建账号'
  $('pass').autocomplete = register ? 'new-password' : 'current-password'
}
$('gate').onsubmit = async e => {
  e.preventDefault()
  busyToggle(true)
  try {
    const data = await api(register ? 'register' : 'login', {
      login: $('loginID').value,
      password: $('pass').value,
      nickname: $('nickname').value,
      code: $('signupCode').value
    })
    token = data.token
    sessionStorage.setItem('ihw-session', token)
    $('gate').reset()
    await start()
  } catch (e) {
    fail(e)
  } finally {
    busyToggle(false)
  }
}

function theme(dark) {
  document.documentElement.classList.toggle('night', dark)
  $('night').innerHTML = dark ? '☀ <span>浅色模式</span>' : '☾ <span>深色模式</span>'
}
theme(localStorage.getItem('ihw-theme') === 'night')
$('night').onclick = () => {
  const dark = !document.documentElement.classList.contains('night')
  theme(dark)
  localStorage.setItem('ihw-theme', dark ? 'night' : 'day')
}
async function start() {
  await refresh()
  $('login').hidden = true
  for (const id of ['app', 'account', 'settings', 'mast']) $(id).hidden = false
  if (!room) await select(info.rooms.find(r => r.kind === 'assistant').id, false)
  watch()
}
async function refresh() {
  const seq = ++serial,
    r = room
  const snapshot = await api('state', {
    room: r
  })
  if (seq < applied || room !== r) return
  await bridge(snapshot, r)
  if (seq < applied || room !== r) return
  snapshot.active = r
  applied = seq
  info = snapshot
  $('account').textContent = info.me.name + ' ▾'
  $('account').title = '我的聊天号 ' + info.me.number
  $('settings').textContent = '我的 AI'
  $('settings').title = '回复风格 · ' + styleName(info.style) + ' / ' + (info.configured ? '个人 API' : '本地灵感卡')
  paint()
  rememberVisible()
  list()
}

function list() {
  const query = $('conversation-search').value.trim().toLowerCase()
  for (const [id, kind] of [
      ['direct-category-dot', 'direct'],
      ['group-unread-dot', 'group']
    ]) {
    $(id).hidden = !info.rooms.some(r => r.kind === kind && unread(r))
  }
  const pending = info.rooms.filter(r => r.box === 'request').length
  $('contact-request-count').textContent = pending || ''
  $('contact-request-count').hidden = !pending
  $('tab-chat').setAttribute('aria-pressed', tab === 'direct')
  $('tab-groups').setAttribute('aria-pressed', tab === 'group')
  $('hidden-conversations-toggle').textContent = tab === 'hidden' ? '返回列表' : '已收起'
  $('chat-notes-open').classList.toggle('current', ['request', 'ignored'].includes(tab))

  function item(r) {
    const ai = r.kind === 'assistant'
    return `<button class="thread ${room===r.id?'chosen':''}" data-action="room:${r.id}">
    ${ai?mark:avatar(r.title)}<span class="summary"><strong>${esc(r.title)}</strong>
    <small>${esc(r.needs_consent ? '留言内容已隐藏' : r.preview || (ai?'有什么有意思的？':'聊两句吧'))}</small></span>
    <time>${r.at?time(r.at):''}${unread(r)?'<span class="unseen" aria-label="有新消息"></span>':''}</time></button>`
  }
  const matches = r => r.title.toLowerCase().includes(query)
  const bot = info.rooms.find(r => r.kind === 'assistant')
  const rows = info.rooms.filter(r => r.box === tab && matches(r))
  let extra = ''
  if (tab === 'request') extra = button('ignored', '查看已忽略的来信', 'link')
  if (tab === 'ignored') extra = button('request', '返回初次来信', 'link')
  const labels = {
    direct: '最近会话',
    group: '群聊',
    hidden: '已收起',
    request: '初次来信',
    ignored: '已忽略',
    blocked: '已阻止'
  }
  const vacation = !query && (tab === 'direct' || tab === 'request')
  const empty = vacation ?
    `<div class="day-off"><img alt="戴墨镜休假的聊天气泡" src="./holiday.png">
      <p>${tab==='direct'?'想聊的时候，点 ＋ 就好。':'没有新来信，歇会儿吧。'}</p></div>` :
    `<p class="muted">${query?'没有匹配的会话':tab==='group'?'点击 ＋，创建或加入群聊。':'这里暂时没有消息。'}</p>`
  $('conversation-list').innerHTML = (tab === 'direct' && matches(bot) ? item(bot) : '') +
    `<h3>${labels[tab]}</h3>` + (rows.length ? rows.map(item).join('') : empty) + extra
}

function switchTab(next) {
  tab = next
  $('conversation-search').value = ''
  list()
}
$('tab-chat').onclick = () => {
  switchTab('direct')
  select(info.rooms.find(r => r.kind === 'assistant').id, false).catch(fail)
}
$('tab-groups').onclick = () => {
  switchTab('group')
  select(info.rooms.find(r => r.box === 'group')?.id || null, false).catch(fail)
}
$('hidden-conversations-toggle').onclick = () => switchTab(tab === 'hidden' ? 'direct' : 'hidden')
$('conversation-search').oninput = list
$('chat-notes-open').onclick = () => switchTab('request')
$('back-conversations').onclick = () => $('chat-screen').classList.remove('reading')

function select(id, read = true) {
  if (room !== id) {
    if (room) drafts.set(room, input.value)
    menu = null
    room = id
    input.value = drafts.get(room) || ''
    $('messages').replaceChildren()
    $('suggestions').replaceChildren()
    $('hint').textContent = ''
    $('composer').hidden = true
    $('peer-title').textContent = '正在打开…'
  }
  $('chat-screen').classList.toggle('reading', read)
  return refresh()
}

function sealedNote(r) {
  const actions = r.box === 'blocked' ? button('unblock', '解除阻止', 'idea') :
    r.box === 'ignored' ? button('recover', '移回来信', 'idea') :
    button('receive:' + r.id, '同意接收', 'primary') +
    '<div class="note-options">' + button('ignore', '忽略') + button('block', '阻止') + '</div>'
  return `<div class="welcome sealed-note">
    <svg width="80" height="68" viewBox="0 0 80 68" aria-hidden="true">
      <rect x="6" y="9" width="68" height="48" rx="12" fill="var(--soft)" stroke="var(--stroke)" stroke-width="2"/>
      <path d="M10 15 34 34Q40 39 46 34L70 15" fill="none" stroke="currentColor" stroke-width="3" stroke-linecap="round"/>
      <circle cx="61" cy="48" r="17" fill="var(--button)" stroke="var(--paper)" stroke-width="3"/>
      <rect x="54" y="46" width="14" height="10" rx="3" fill="white"/>
      <path d="M57 46V44a4 4 0 0 1 8 0v2" fill="none" stroke="white" stroke-width="2.5"/>
    </svg>
    <h2>${esc(r.title)} 给你留了一条消息</h2>
    <p>同意接收后才能看到内容。<br>对方不会收到已读提示，回不回复由你决定。</p>
    ${actions}</div>`
}

function paint() {
  $('quick').hidden = true
  const r = current()
  if (!r) {
    $('composer').hidden = true
    $('hint').textContent = ''
    $('peer-identity').firstElementChild.outerHTML = mark
    $('peer-title').textContent = tab === 'group' ? '群聊' : '聊天'
    $('peer-title').disabled = true
    $('peer-subtitle').textContent = '选择一段会话'
    $('room-settings-toggle').hidden = true
    $('suggestions').replaceChildren()
    $('messages').innerHTML = '<div class="welcome">' + mark + '<h2>一起聊点什么？</h2>' + button('create', '创建群聊', 'idea') + button('join', '用口令加入群聊', 'idea') + '</div>'
    return
  }
  $('peer-title').disabled = false
  const ai = r.kind === 'assistant',
    group = r.kind === 'group'
  $('peer-identity').firstElementChild.outerHTML = ai ? mark : avatar(r.title)
  $('peer-title').textContent = r.title
  $('peer-subtitle').textContent = ai ? styleName(info.style) + ' · ' + (info.configured ? '使用我的 API' : '本地灵感卡') : group ? r.count + ' 人 · 群聊' : '个人会话'
  $('room-settings-toggle').hidden = false
  const log = $('messages'),
    bottom = log.scrollHeight - log.clientHeight - log.scrollTop < 60
  if (r.needs_consent) {
    $('peer-subtitle').textContent = '初次来信'
    $('composer').hidden = true
    $('hint').textContent = ''
    $('suggestions').replaceChildren()
    log.innerHTML = sealedNote(r)
    return
  }
  const blocks = info.messages.map(m => {
    const meta = m.ai ? (m.mode === 'local' ? '本地灵感卡' : 'AI 生成') : ''
    return `<div class="message ${m.mine?'mine':''}">${m.ai?mark:m.mine?'':avatar(m.name)}
    <div class="content"><div class="meta"><b>${esc(m.name)}</b> ${meta?'<span>'+meta+'</span>':''}<time>${time(m.at)}</time></div>
    <div class="bubble">${esc(m.body)}</div>
    ${m.error?'<p class="error">'+esc(m.error)+'</p>':''}</div></div>`
  }).join('')
  log.innerHTML = (info.older ? button('earlier', '查看更早消息', 'link wide') : '') + blocks || (ai ? `<div class="welcome">${mark}<h2>今天想聊点什么？</h2>
  <p>${info.configured?'使用你的个人 API，只发送本次问题。':'抽张话题纸条，或接入自己的 API 和橘猫同学聊聊。'}</p>
  ${button('fun','有什么有意思的？','idea')}${button('topic','抽张话题纸条','idea')}${!info.configured?button('api','设置回复风格与 API','link'):''}</div>` : '<div class="muted center">从第一句话开始。</div>')
  if (bottom) log.scrollTop = log.scrollHeight
  const pending = info.messages.some(m => m.status === 'pending')
  $('suggestions').innerHTML = pending ? '<div class="busy">橘猫同学正在思考…</div>' :
    r.box === 'request' ? '<div class="control">你回复后，对方才能继续发。' + button('ignore', '忽略') + button('block', '阻止') + '</div>' :
    r.box === 'ignored' ? button('recover', '移回来信') : r.box === 'blocked' ? button('unblock', '解除阻止') :
    r.waiting ? '<div class="muted center">已留言，收到回复后可以继续聊。</div>' : ''
  $('composer').hidden = r.waiting || ['ignored', 'blocked'].includes(r.box)
  input.placeholder = ai ? '有什么想聊的？' : r.box === 'request' ? '直接回复…' : '接着聊，或输入 @橘猫同学 提问…'
  hint()
}

function hint() {
  const r = current()
  if (!r || $('composer').hidden) {
    $('hint').textContent = '';
    return
  }
  const active = r.kind === 'assistant' || mention.test(input.value)
  const short = /^[@＠](?:助手|橘猫(?:同学)?|AI\s*助手)?$/i.test(input.value.trim())
  $('quick').hidden = !short
  $('quick').innerHTML = short ? button('fun', '有什么有意思的？', 'idea') + button('game', '玩个小游戏', 'idea') + button('debate', '给个辩题', 'idea') : ''

  const note = r.kind === 'assistant' ? '仅你可见' : r.kind === 'group' ? '回答对全群可见' : '回答对双方可见'
  $('hint').textContent = active ? styleName(info.style) + ' · ' + (info.configured ? '个人 API 只接收本次提问。' : '本地灵感卡，不调用模型。') + note + '。' : ''
  $('send-button').disabled = sending.has(room) || !input.value.trim()
}
input.oninput = () => {
  keys.delete(room);
  hint()
}

function fill(value) {
  input.value = value
  keys.delete(room)
  hint()
  input.focus()
}
$('mention').onclick = () => fill(mention.test(input.value) ? input.value : '@橘猫同学 ' + input.value)
$('emoji-toggle').onclick = () => dialog('表情', ['🙂', '😂', '🥳', '🤔', '👏', '🙌', '✨', '💡', '📚', '☕', '🌙', '🐈'].map(e => button('emoji:' + e, e, 'emoji')).join(''))

const kinds = {
  casual: '随口聊聊',
  imagine: '来点脑洞',
  reflect: '聊点真的',
  photo: '此刻画面',
  outing: '一起出去'
}
let category = 'casual',
  paper = ''

function topics() {
  const options = topicQuestions[category].filter(x => x !== paper)
  paper = options[Math.floor(Math.random() * options.length)]
  const ai = current()?.kind === 'assistant'
  dialog('话题纸条', `<div class="genres">${Object.entries(kinds).map(([id,label])=>button('genre:'+id,label,id===category?'picked':'')).join('')}</div>
 <div class="paper"><small>${kinds[category]}</small><p>${esc(paper)}</p></div>
 <div class="actions">${button('redraw','再抽一张','link')}<div class="grow"></div>${button('insert','放进输入框','primary')}</div>
 <p class="fine">${ai?'你正在和橘猫同学聊天。':'可以直接发给对方，也可以加上 @橘猫同学 邀它一起聊。'}</p>`)
}
$('topic-open').onclick = topics
input.onkeydown = e => {
  if (e.key === 'Enter' && !e.shiftKey && !e.isComposing && e.keyCode !== 229) {
    e.preventDefault()
    if (!sending.has(room)) $('composer').requestSubmit()
  }
}
$('composer').onsubmit = async e => {
  e.preventDefault()
  const r = room,
    body = input.value.trim()
  if (!body || sending.has(r) || $('composer').hidden) return
  sending.add(r);
  hint()
  if (!keys.has(r)) keys.set(r, key())
  try {
    const receipt = await api('send', {
      room: r,
      body,
      key: keys.get(r),
      configured: info.configured
    })
    if (!receipt.mid) throw Error('尚未确认保存，请重试')
    if (room === r && input.value.trim() === body) fill('')
    if (drafts.get(r)?.trim() === body) drafts.delete(r)
    if (room === r && ['request', 'hidden'].includes(current()?.box)) tab = current().kind
    await refresh()
    if (room === r) $('messages').scrollTop = $('messages').scrollHeight
  } catch (e) {
    fail(e)
  } finally {
    sending.delete(r);
    hint()
  }
}

async function apiSettings() {
  const settings = await api('settings', {
    action: 'get'
  })
  const style = settings.style
  dialog('我的 AI', `<div class="aiHeader">${mark}<div><b>橘猫同学</b><small>谁提问，就使用谁的设置。</small></div></div>
 <fieldset class="voice"><legend>回复风格</legend><div>${Object.entries(styles).map(([id,row])=>`<label><input type="radio" name="voice" value="${id}" ${id===style?'checked':''}><span>${row[0]}</span></label>`).join('')}</div></fieldset>
 <section class="sample"><small>语气示例 · 下班后只有半小时，做点什么？</small><p id="sample">${styles[style][1]}</p></section>
 <details id="connector" ${settings.enabled?'':'open'}><summary>个人 API <span>${settings.enabled?'已接入':'可选'}</span></summary>
 <p class="fine">支持 Chat Completions 兼容接口。密钥在聊天服务器加密保存，测试连接可能产生费用。</p>
 <label>接口地址<input id="url" type="url" placeholder="https://你的服务地址/v1" value="${esc(settings.url)}" autocomplete="off"></label>
 <label>模型 ID<input id="model" value="${esc(settings.model)}" placeholder="服务商提供的模型标识" autocomplete="off"></label>
 <label>API Key<input id="secret" type="password" autocomplete="new-password" placeholder="${settings.enabled?'已保存 · 更换接口或模型须重新填写':'请粘贴自己的密钥'}"></label>
 <div class="actions">${settings.enabled?button('forget','移除 API','danger'):''}<div class="grow"></div>${button('test','测试连接','link')}</div></details>
 <button type="button" data-action="save" class="primary wide">保存设置</button>`)
  modal.querySelectorAll('[name=voice]').forEach(el => el.onchange = () => {
    $('sample').textContent = styles[el.value][1]
  })
}
$('settings').onclick = () => apiSettings().catch(fail)
$('account').onclick = () => dialog('我的账号', `<div class="person">${avatar(info.me.name)}<b>${esc(info.me.name)}</b> · 聊天号 ${info.me.number}</div>
 ${button('copy','复制聊天号','setting')}${button('reminders','消息提醒','setting')}${button('api','我的 AI','setting')}${button('blocked','已阻止的号码','setting')}${button('logout','退出登录','setting danger')}`)
$('sidebar-new').onclick = () => dialog('新建会话', `<p>我的聊天号 · ${info.me.number}</p>
 ${button('direct','给朋友留言','setting')}${button('create','创建群聊','setting')}${button('join','用口令加入群聊','setting')}`)

function details() {
  const r = current()
  if (r.kind === 'assistant') return apiSettings()
  let content = r.kind === 'group' ? `<p>成员 · ${r.members.map(esc).join('、')}</p>${r.code?'<label>分享入群口令<input readonly id="groupCode" value="'+r.code+'"></label>'+button('copyGroup','复制口令','setting'):''}` :
    (r.box === 'blocked' ? button('unblock', '解除阻止', 'setting') : button('rename', '设置私人备注', 'setting') + button('block', '阻止联系', 'setting danger'))
  if (!['request', 'ignored', 'blocked'].includes(r.box)) content += button(r.box === 'hidden' ? 'restore' : 'hide', r.box === 'hidden' ? '放回会话' : '收起会话', 'setting')
  dialog(r.title, content)
}
$('room-settings-toggle').onclick = $('peer-title').onclick = () => Promise.resolve(details()).catch(fail)

function question(number = '') {
  dialog('给朋友留言', `<label>对方的聊天号<input id="number" value="${esc(number)}" inputmode="numeric"></label>${button('find','查找','primary wide')}`)
}
async function openRoom(id, kind) {
  modal.close()
  tab = kind
  $('conversation-search').value = ''
  showChat()
  await select(id)
}
async function organize(action, fields = {}) {
  const r = current()
  await api('organize', {
    room: r.id,
    action,
    ...fields
  })
  modal.close()
  if (action !== 'rename') {
    tab = action === 'recover' ? 'request' : r.kind
    await select(info.rooms.find(x => x.kind === 'assistant').id, false)
  } else await refresh()
}
async function execute(action, arg, b) {
  const val = id => $(id).value.trim()
  switch (action) {
    case 'receive': {
      const id = Number(arg)
      if (room !== id || !current()?.needs_consent || current().box !== 'request') return
      await api('organize', {room: id, action: 'receive'})
      if (room === id) await refresh()
      return
    }
    case 'earlier':
      return loadEarlier()
    case 'reminders':
      return reminders()
    case 'startPush':
      return enablePush()
    case 'stopPush':
      return stopPush()
    case 'testPush':
      await api('push', {
        action: 'test'
      })
      modal.close()
      return status('推送服务已接收，请检查设备通知')
    case 'close':
      return modal.close()
    case 'api':
      return apiSettings()
    case 'save':
    case 'test':
      b.textContent = action === 'test' ? '测试中…' : '保存中…'
      try {
        const style = modal.querySelector('input[name=voice]:checked').value
        const changed = ['url', 'model', 'secret'].some(id => $(id).value.trim() !== $(id).defaultValue.trim())
        const sent = {
          style,
          action: action === 'save' && !changed ? 'style' : action,
          url: val('url'),
          model: val('model'),
          key: val('secret')
        }
        const box = modal.querySelector('.error')
        box.textContent = ''
        box.classList.remove('success')
        await api('settings', sent)
        if (!b.isConnected) return
        if (action === 'test') {
          if (sent.url !== val('url') || sent.model !== val('model') || sent.key !== val('secret')) return;
          if (b.isConnected) {
            box.classList.add('success');
            box.textContent = '连接成功，保存后生效。'
          }
          return
        }
        modal.close();
        await refresh();
        return status('已保存 · ' + styleName(style))
      } finally {
        b.textContent = action === 'test' ? '测试连接' : '保存设置'
      }
    case 'forget':
      await api('settings', {
        action: 'clear'
      });
      modal.close();
      await refresh();
      return status('已移除配置，切回本地灵感卡')
    case 'logout':
      await api('logout');
      sessionStorage.removeItem('ihw-session');
      location.reload();
      return
    case 'copy':
    case 'copyGroup':
      await navigator.clipboard.writeText(action === 'copy' ? info.me.number : val('groupCode'));
      modal.close();
      return status('已复制')
    case 'room':
      return select(Number(arg))
    case 'ignored':
    case 'blocked':
    case 'request':
      modal.close();
      switchTab(action);
      return
    case 'ignore':
    case 'recover':
    case 'hide':
    case 'restore':
    case 'block':
    case 'unblock':
      return organize(action)
    case 'rename':
      return dialog('私人备注', '<label>只有自己可见，留空恢复昵称<input id="note" maxlength="24"></label>' + button('saveNote', '保存', 'primary wide'))
    case 'saveNote':
      return organize('rename', {
        note: val('note')
      })
    case 'emoji':
      modal.close();
      return fill(input.value + arg)
    case 'game':
      return fill('@橘猫同学 来个两分钟就能玩的小游戏，给出第一题。')
    case 'debate':
      return fill('@橘猫同学 给一个反常识的辩题，并为双方各写一个论点。')
    case 'fun':
      modal.close();
      return fill('@橘猫同学 有什么有意思的？')
    case 'topic':
      return topics()
    case 'genre':
      category = arg
      return topics()
    case 'redraw':
      return topics()
    case 'insert':
      modal.close()
      return fill([input.value.trim(), paper].filter(Boolean).join(' '))
    case 'direct':
      return question(arg)
    case 'find': {
      const number = val('number')
      const peer = await api('lookup', {
        number
      })
      if (peer.room) return openRoom(peer.room, 'direct')
      dialog('给' + peer.name + '留言', '<p>对方同意接收后才能看到内容。收到回复前，只能留一条。</p><textarea id="note" maxlength="1000" rows="4" placeholder="你好，我们在广场上聊过……"></textarea>' + button('start:' + number, '发送留言', 'primary wide'))
      return
    }
    case 'start': {
      if (!b.dataset.key) b.dataset.key = key()
      const res = await api('send', {
        number: arg,
        body: val('note'),
        key: b.dataset.key
      });
      return openRoom(res.room, 'direct')
    }
    case 'create':
      return dialog('创建群聊', '<label>群名称<input id="title" maxlength="36" placeholder="例如，周末出逃计划"></label>' + button('make', '创建', 'primary wide'))
    case 'make': {
      const data = await api('group', {
        action: 'create',
        title: val('title')
      });
      await openRoom(data.room, 'group');
      return dialog('群聊已创建', '<label>分享入群口令<input readonly id="groupCode" value="' + esc(data.code) + '"></label>' + button('copyGroup', '复制口令', 'setting'))
    }
    case 'join':
      return dialog('加入群聊', '<label>入群口令<input id="code"></label>' + button('preview', '查看群聊', 'primary wide'))
    case 'preview': {
      const code = val('code'),
        g = await api('group', {
          action: 'preview',
          code
        })
      return dialog(g.title, '<p>已有 ' + g.count + ' 人。加入后可以看到新消息，之前的记录不开放。</p>' + button('enterGroup:' + code, '确认加入', 'primary wide'))
    }
    case 'enterGroup':
      return openRoom((await api('group', {
        action: 'join',
        code: arg
      })).room, 'group')
    case 'post':
    case 'reply':
      return dialog(action === 'post' ? '发个动态' : '回复动态', '<textarea id="postText" rows="5" maxlength="2400" placeholder="分享你此刻的心情…"></textarea><p>本实例所有登录用户可见。</p>' + button('publish:' + arg, '发布', 'primary wide'))
    case 'publish':
      if (!val('postText')) throw Error('先写点内容吧。');
      await forum({
        body: val('postText'),
        parent: arg ? Number(arg) : null
      });
      modal.close();
      return
  }
}
document.addEventListener('click', async e => {
  const b = e.target.closest('[data-action]')
  if (!b || b.disabled) return
  const [action, ...rest] = b.dataset.action.split(':')
  b.disabled = true
  try {
    await execute(action, rest.join(':'), b)
  } catch (err) {
    fail(err)
  } finally {
    b.disabled = false
  }
})

function showChat() {
  $('forum').hidden = true;
  $('chat-screen').hidden = false
  $('forum-tab').classList.remove('selected');
  $('chat-tab').classList.add('selected')
}
$('chat-tab').onclick = showChat
async function forum(data = {}) {
  const {
    posts
  } = await api('posts', data)
  const author = p => `<div class="person">${avatar(p.name)}<b>${esc(p.name)}</b><time>${time(p.at)}</time><div class="grow"></div>${p.mine?'':button('direct:'+p.number,'留言','link')}</div>`
  $('forum').innerHTML = `<div class="row"><h2>广场</h2><div class="grow"></div>${button('post','发个动态','primary')}</div>` +
    (posts.filter(p => !p.parent).map(p => `<article>${author(p)}<p>${esc(p.body)}</p>${button('reply:'+p.id,'回复','link')}
 ${posts.filter(x=>x.parent===p.id).reverse().map(x=>'<section>'+author(x)+'<p>'+esc(x.body)+'</p></section>').join('')}</article>`).join('') || '<p class="muted center">这里还很安静，发条动态吧。</p>')
}
$('forum-tab').onclick = () => {
  $('chat-screen').hidden = true;
  $('forum').hidden = false
  $('forum-tab').classList.add('selected');
  $('chat-tab').classList.remove('selected')
  forum().catch(fail)
}
$('codeLabel').hidden = location.protocol !== 'https:'
