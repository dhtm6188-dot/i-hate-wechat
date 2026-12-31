// No caching of authenticated responses. A notification is only a hint to resync.
self.addEventListener('install', event => event.waitUntil(self.skipWaiting()))
self.addEventListener('activate', event => event.waitUntil(self.clients.claim()))
self.addEventListener('push', event => {
  event.waitUntil(self.registration.showNotification('I Hate WeChat', {
    body: '有新消息，轻点打开聊天。',
    icon: new URL('icon-180.png', self.registration.scope).href,
    tag: 'ihw-message'
  }))
})
self.addEventListener('notificationclick', event => {
  event.notification.close()
  event.waitUntil((async () => {
    const windows = await self.clients.matchAll({
      type: 'window',
      includeUncontrolled: true
    })
    for (const win of windows) {
      if (win.url.startsWith(self.registration.scope)) {
        await win.focus()
        win.postMessage('inbox')
        return
      }
    }
    return self.clients.openWindow(self.registration.scope + '#inbox')
  })())
})
