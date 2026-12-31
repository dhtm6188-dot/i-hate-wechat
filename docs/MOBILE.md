# 两台 iPhone 试聊

两台手机要打开同一台持续运行的 HTTPS 服务。GitHub 保存源码，[GitHub Pages](https://docs.github.com/en/pages/getting-started-with-github-pages/what-is-github-pages) 只提供静态网站托管，无法运行这个 Python 消息服务。

## 使用者

1. 在 iOS 16.4 或更新版本的 iPhone 上，用 Safari 打开管理员发来的 HTTPS 入口。两人可以使用不同网络。
2. 点分享，选「添加到主屏幕」。如果有「作为 Web App 打开」选项，请开启。从桌面图标进入，再注册或登录。注册使用管理员单独交付的口令和自己的测试密码。不要把注册口令发到公开仓库。
3. 登录后点右上昵称 → 消息提醒 → 开启这台设备的提醒。在系统对话框中选择允许。再点「发送测试提醒」，看通知中心是否收到。每台手机分别操作。参见 [WebKit 的 iPhone Web Push 说明](https://webkit.org/blog/13878/web-push-for-web-apps-on-ios-and-ipados/)。
4. 一人点右上昵称复制聊天号，另一人点 ＋ 给对方留言。打开「初次来信」后，只有点[「同意接收」](consent-mobile.png)才会显示正文。也可以不看内容直接忽略或阻止。接收不会通知发件人，回复后双方才能继续聊。
5. 双方先互发普通消息，再让一人锁屏，另一人发一条新消息。锁屏只显示通用提醒。点开后用当前账号重新同步。没有收到通知时检查系统权限、专注模式和网络。超过七天或退出账号后需要重新登录并重新启用提醒。

## 消息为什么能补回来

- 服务端将消息与对应设备的待提醒任务写入同一 SQLite 事务，提交后确认。发送遇到网络中断时请保留输入框中的原消息重试。服务器按账号与客户端消息标识去重。刷新或关闭前未确认的输入仍可能丢失。
- 页面打开时使用 HTTPS 长轮询。服务器有变化会立即唤醒请求，空闲约 18 秒返回一次。进程重启改变版本标记，前台恢复及网络切换时主动同步。客户端按会话和消息编号合并，不用时间戳排序补收。
- 会话先取最近 100 条。已有本机阅读位置时，一次最多自动向前补九页，更早的可点「查看更早消息」。新设备首次打开没有本地阅读位置。入群前的记录不会补给后来者。阅读点只存本浏览器，不向其他成员显示。
- 推送不携带聊天正文、群名、发件人或账号信息。初次来信、橘猫生成结果与广场动态不推送。正常私聊和群聊按设备、会话合并待发任务。暂时性错误最多再试四次，失效订阅回收。退出登录撤销该会话的设备登记。已发送至推送服务的提醒无法收回。
- 「推送服务已接收」只说明上游接受请求，[系统仍可能延迟或不投递](https://developer.apple.com/documentation/usernotifications/sending-notification-requests-to-apns)。锁屏通知不能作为消息保存成功或对方已读的凭据。

## 自托管

使用单个 Python 3.10+ 服务进程和本地持久磁盘，推荐单独的 HTTPS 域名。不要用多个进程同时写同一数据库或启动多个推送队列。测试实例默认限制 10 个账号。

```sh
python3 -m venv .venv
.venv/bin/python -m pip install -r requirements-mobile.txt
export IHW_ORIGIN=https://chat.example.org
export IHW_PREFIX=/
export IHW_DATA="$PWD/data"
export IHW_MAX_USERS=10
export IHW_PUSH_CONTACT=https://chat.example.org
export IHW_REGISTRATION_CODE="$(.venv/bin/python -c 'import secrets; print(secrets.token_urlsafe(24))')"
.venv/bin/python serve.py
```

请替换示例域名。注册口令应通过密码管理器或受限配置文件保存和传递，不要写入 Git。IHW_PUSH_CONTACT 使用公开 HTTPS 联系网址或 mailto 地址。留空可关闭系统推送。由进程管理器设置开机启动与失败重启，数据目录只允许专用服务账号读写。

在已配置 TLS 的 Nginx 虚拟主机内，使用以下代理规则。若部署在子路径，将 location 设为该目录，如 /chat/，将 IHW_PREFIX 设为 /chat/，IHW_ORIGIN 只填协议与域名。保留 proxy_pass 末尾的斜线。Cookie 与 Service Worker 限定路径，但同一域名的脚本并非完全隔离。

```nginx
location ^~ / {
    client_max_body_size 64k;
    proxy_pass http://127.0.0.1:8791/;
    proxy_set_header Host $host;
    proxy_set_header X-Forwarded-Proto https;
    proxy_set_header X-Forwarded-For $remote_addr;
    proxy_set_header Cookie "ihw_mobile=$cookie_ihw_mobile";
    proxy_read_timeout 55s;
    proxy_buffering off;
    proxy_cache off;
}
```

备份要包含 SQLite 一致性快照、forum.key、push.key 和配置。还原前先在隔离目录验证。当前实现适合少量受邀测试者，未实现端到端加密、敏感数据安全擦除、跨区域容灾和大规模并发。勿用于敏感对话。
