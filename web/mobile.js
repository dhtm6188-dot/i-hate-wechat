'use strict'
// This file is loaded after chat.js, no remote scripts and no background message cache.
const httpsSite = location.protocol === 'https:'
const hasWorker = 'serviceWorker' in navigator && window.isSecureContext
const worker = hasWorker ? navigator.serviceWorker.register('./sw.js').then(() => navigator.serviceWorker.ready).catch(() => null) : Promise.resolve(null)
const seenKey = r => 'ihw-read:' + info.me.number + ':' + r.id

function unread(r) {
  return !r.last_mine && ['direct', 'group'].includes(r.box) && Number(localStorage.getItem(seenKey(r)) || 0) < r.last_id
}

function rememberVisible() {
  const log = $('messages'),
    r = current()
  if (!r || document.hidden || !log.offsetHeight || $('chat-screen').hidden) return
  if (info.active === r.id && log.scrollHeight - log.clientHeight - log.scrollTop < 60 && info.messages.at(-1)?.id === r.last_id) {
    localStorage.setItem(seenKey(r), String(r.last_id))
  }
}
$('messages').addEventListener('scroll', () => {
  if (current() && unread(current())) {
    rememberVisible();
    if (!unread(current())) list()
  }
})

function netState(up) {
  $('network').hidden = up
  $('network').textContent = up ? '' : navigator.onLine ? '正在重连，未确认的消息请稍后重试。' : '当前离线，联网后将自动同步。'
}

function mergeRows(first, second) {
  const messages = new Map(first.map(row => [row.id, row]))
  for (const row of second) messages.set(row.id, row)
  return Array.from(messages.values()).sort((a, b) => a.id - b.id)
}
async function bridge(snapshot, r) {
  if (!r || snapshot.rooms.some(item => item.id === r && item.needs_consent)) return
  const previous = info?.active === r ? info.messages : []
  const last = previous.at(-1)?.id || Number(localStorage.getItem(seenKey({
    id: r
  })) || 0)
  if (!last) return
  let pages = 0
  while (snapshot.older && snapshot.messages[0]?.id > last && pages++ < 9) {
    const page = await api('history', {
      room: r,
      before: snapshot.messages[0].id
    })
    if (room !== r) return
    snapshot.messages = mergeRows(page.messages, snapshot.messages)
    snapshot.older = page.older
  }
  if (previous.length && (!snapshot.older || snapshot.messages[0]?.id <= last)) {
    if (previous[0].id < snapshot.messages[0]?.id) snapshot.older = info.older
    snapshot.messages = mergeRows(previous, snapshot.messages)
  }
}
async function loadEarlier() {
  const r = room
  const before = info.messages[0]?.id
  if (!before || current()?.needs_consent) return
  const page = await api('history', {
    room: r,
    before
  })
  if (r !== room || info.active !== r || current()?.needs_consent) return
  const log = $('messages'),
    offset = log.scrollHeight - log.scrollTop
  info.messages = mergeRows(page.messages, info.messages)
  info.older = page.older
  paint()
  log.scrollTop = log.scrollHeight - offset
}
let generation = 0
async function watch() {
  const mine = ++generation
  let retry = 750
  while (token && mine === generation && !document.hidden) {
    try {
      const next = await api('changes', {
        since: version
      })
      if (mine !== generation) return
      if (next.version !== version) {
        await refresh()
        if (mine !== generation) return
        version = next.version
      }
      netState(true)
      retry = 750
    } catch {
      if (mine !== generation) return
      netState(false)
      await new Promise(done => setTimeout(done, retry + Math.random() * 300))
      retry = Math.min(12000, retry * 2)
    }
  }
}
let changes

function resync() {
  if (!token || document.hidden) return
  changes?.abort()
  version = ''
  watch()
}
window.addEventListener('online', resync)
window.addEventListener('offline', () => {
  if (token) netState(false)
})
window.addEventListener('pageshow', e => {
  if (e.persisted) resync()
})
document.addEventListener('visibilitychange', () => {
  if (document.hidden) {
    generation++;
    changes?.abort()
  } else resync()
})
async function openInbox() {
  if (!token || !info) return
  await refresh()
  const latest = info.rooms.find(unread) || info.rooms.find(r => ['direct', 'group'].includes(r.box))
  if (latest) await openRoom(latest.id, latest.kind)
}
if (hasWorker) navigator.serviceWorker.addEventListener('message', e => {
  if (e.data === 'inbox') openInbox().catch(fail)
})
let registration, pushInfo
async function reminders() {
  const help = '<p>iPhone 请先在 Safari 打开 HTTPS 网址，点「分享 → 添加到主屏幕」，再从桌面图标打开并授权通知。</p>'
  if (!httpsSite || !hasWorker || !('PushManager' in window) || !('Notification' in window)) {
    return dialog('消息提醒', help + '<p>当前只能在打开聊天时接收。没有锁屏提醒也可在回来时补收。</p>')
  }
  registration = await worker
  pushInfo = await api('push', {
    action: 'status'
  })
  if (!registration || !pushInfo.available) return dialog('消息提醒', help + '<p>这个站点尚未启用 Web Push，或设备不支持。</p>')
  const sub = await registration.pushManager.getSubscription()
  const enabled = pushInfo.enabled && sub && Notification.permission === 'granted'
  dialog('消息提醒', '<p>仅提醒普通私聊和群聊。初次来信保持静默。锁屏不显示姓名或消息原文。</p>' +
    (enabled ? button('testPush', '发送测试提醒', 'primary wide') + button('stopPush', '关闭这台设备的提醒', 'setting') :
      (Notification.permission === 'denied' ? '<p>通知权限已关闭，请在系统通知设置中允许本应用发送通知。</p>' : button('startPush', '开启这台设备的提醒', 'primary wide'))) +
    (pushInfo.enabled && !enabled ? button('stopPush', '移除旧订阅', 'setting') : ''))
}
async function enablePush() {
  if ((await Notification.requestPermission()) !== 'granted') throw Error('没有获得通知权限。')
  const k = pushInfo.publicKey.replaceAll('-', '+').replaceAll('_', '/')
  const bytes = Uint8Array.from(atob(k + '='.repeat((4 - k.length % 4) % 4)), s => s.charCodeAt(0))
  const old = await registration.pushManager.getSubscription()
  if (old && String(new Uint8Array(old.options.applicationServerKey)) !== String(bytes)) await old.unsubscribe()
  const sub = await registration.pushManager.subscribe({
    userVisibleOnly: true,
    applicationServerKey: bytes
  })
  await api('push', {
    action: 'subscribe',
    subscription: sub.toJSON()
  })
  return reminders()
}
async function stopPush() {
  await api('push', {
    action: 'unsubscribe'
  })
  const sub = await registration.pushManager.getSubscription()
  if (sub) await sub.unsubscribe()
  modal.close()
  status('本机提醒已关闭')
}
async function boot() {
  if (httpsSite && !token) {
    token = (await api('resume')).token
    if (token) sessionStorage.setItem('ihw-session', token)
  }
  if (token) {
    await start()
    if (location.hash === '#inbox') {
      history.replaceState(null, '', location.pathname);
      await openInbox()
    }
  }
}
async function bootstrap() {
  if (!token && !httpsSite) return
  let wait = 1000
  while (true) {
    try {
      await boot();
      netState(true);
      return
    } catch (e) {
      netState(false)
      await new Promise(done => setTimeout(done, wait))
      wait = Math.min(wait * 2, 15000)
    }
  }
}
bootstrap()
