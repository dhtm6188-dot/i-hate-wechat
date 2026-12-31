# I Hate WeChat

![白红主题](brand/preview.png)

[矢量标志](web/logo.svg) · [透明底 PNG](brand/mark.png) · [白底应用图标](brand/app-icon.png)

[没有新来信时的插画](web/holiday.png) · [空收件箱](docs/quiet.png) · [备选双气泡](brand/alternate-pair.svg)

一款可以自己部署的日常聊天应用。用聊天号给人留一句话，想继续就回复。个人会话和群聊分开，消息可以单方收起。需要灵感时抽张纸条，或把橘猫同学叫进来。项目独立开发，与微信及腾讯无隶属关系。

![桌面入口](docs/login.png)

## 和朋友用 iPhone 聊天

[两台手机的安装、通知和自托管指南](docs/MOBILE.md)

在同一个 HTTPS 站点上登录，用聊天号留言。前台用长轮询接收消息，重连后补收历史。iPhone 从主屏幕启动后可选择开启 Web Push。默认不在锁屏上显示聊天正文。

## 在自己的电脑上跑起来

Mac 解压整个包后，双击「启动聊天.command」。如果没有安装本地依赖，脚本将尝试创建虚拟环境并安装。也可以使用 Python 3.10 或以上版本在根目录运行以下命令。

```sh
python3 -m venv .venv
.venv/bin/python -m pip install -r requirements.txt
.venv/bin/python app.py
```

打开 [本机聊天](http://127.0.0.1:8791/) 创建测试账号。保持服务运行，按 Control+C 停止。用第二个浏览器或无痕窗口注册另一账号即可试聊。默认的 app.py 只监听本机回环地址。邀请测试请使用 serve.py 和 HTTPS 反向代理。

| 手机开屏 | 橘猫同学设置 |
| --- | --- |
| ![宇宙中的蓝色地球与欢聚的人群](docs/splash.png) | ![温柔风格](docs/style-mobile.png) |

## 聊两句，不用互加好友

- 点右上昵称复制聊天号。另一人点聊天旁的「＋」输入号码，留一句话。收件人从「初次来信」直接回复，或选择忽略、阻止。私人备注和会话收起只影响自己的列表。
- 通过「＋」创建群聊或用口令加入。最多 12 人，加入前的消息不开放。当前口令长期有效，谨慎分享。
- 「广场」里的动态和回复向本实例所有登录用户显示。可以给作者留言。没有公开的在线时间、已读名单或输入状态。
- 在聊天工具栏点「话题纸条」，从随口聊聊、来点脑洞、聊点真的、此刻画面、一起出去五类中抽取。共 60 张，点「放进输入框」后仍可修改。人和人聊天时直接发纸条不用 AI。

![话题纸条](docs/topics.png)

## 我的 AI

1. 点右上角「我的 AI」。选择活泼、严谨、温柔或简洁，页面会用同一问题展示预写的语气示例。可单独保存风格。每个账号独立设置。
2. 可选接入自己的 Chat Completions 兼容 API。填写服务商提供的 HTTPS 基础地址（如以 /v1 结尾）或完整的 /chat/completions 路径、模型 ID 和 API Key。点击「测试连接」再保存。测试和提问均可能产生服务商费用。修改地址或模型需要重新输入密钥。
3. 在橘猫同学的个人会话中直接问。聊天时用 `@橘猫同学` 召唤，也可以用 `@助手` 或 `@橘猫`，谁提问就用谁的配置。模型只收到本次问题及风格指令，提及时取标记后的文字，不附带群聊历史。回答发在原会话里，群里的所有当前成员都能看到。模型实际用词取决于所选服务。
4. 没有配置接口时会明确显示「本地灵感卡」。这是内置文字，能按风格抽换话题、小游戏或辩题，不提供实时信息和自由问答。模型调用失败时不会冒充成功。

![群聊中的橘猫同学](docs/group.png)

例如，可以发送「@橘猫同学 来个两分钟就能玩的小游戏，给出第一题。」接上模型后也可以试试「@橘猫同学 今晚三个人，预算 100 元，给两个不看手机的活动」。需要私下问时切到橘猫同学会话。

## 项目状态

旧版账号、数据和密钥未导入。当前是小范围试用的文字聊天版本。聊天窗口以 100 条为一页。没有音视频、图片附件或端到端加密。请使用测试密码和非敏感资料。

- [密钥、数据与运行边界](SECURITY.md)
- [代码来源、版本差异及验收方法](docs/DEVELOPMENT.md)
- [开屏原图](web/sunrise.png) · [聊天首页](docs/welcome.png) · [深色界面](docs/dark.png)

## 许可

源代码采用 [MIT 许可](LICENSE)。本项目独立开发，与微信及腾讯无隶属关系，许可不授予第三方商标权。部署自己的版本时建议使用独立的名称和视觉素材。

## English

Self-hosted text chat with separate private and group inboxes, opt-in Web Push and a personal AI endpoint. No mutual friend approval is required. Use Python 3.10+, install requirements.txt and run app.py for local use. See the [mobile deployment guide](docs/MOBILE.md) for the HTTPS pilot. Not end-to-end encrypted.
