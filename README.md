![I Hate WeChat，左边的气泡在坏笑，右边的气泡正在躺椅上晒太阳](brand/preview.png)

# I Hate WeChat

**I hate WeChat. I love chatting.**

我讨厌微信。我喜欢聊天。

所以，我决定自己写一个聊天软件。

这是一个可以自己部署的开源聊天软件。知道聊天号就能给人留句话，不用互加好友。对方想回的时候再回。

[五分钟试聊](#五分钟试聊) · [两台 iPhone 怎么用](docs/MOBILE.md) · [说说你遇到的尴尬](https://github.com/dhtm6188-dot/i-hate-wechat/issues/new) · [English](#english)

## 为什么叫这个名字？

用微信的时候，最让我难受的有三件事。

### 01　加个人要讲人情，删个人像要绝交

领导说「加个微信吧」，不加好像不给面子。加完第一件事，是想想以前发过的朋友圈。

有些人只见过一次，事情办完就再也没说过话。过了几年，整理通讯录时，我还得想一下，万一哪天他给我发消息，发现我把他删了，会不会很尴尬？

反过来，看到别人朋友圈里那条横线，我有时也会猜，是不是我哪里得罪他了。

**我很怀念以前交换电话号码的日子。** 你给我号码，我可以记下来。哪天我把它从通讯录里删了，我们俩也没必要为这件事谈一次。

所以这里用聊天号说话。第一条留言安静地放在「初次来信」里。点进去只看到谁留了言。你可以直接忽略或阻止，也可以点[「同意接收」](docs/consent-mobile.png)再看内容。

**看完可以不回。** 对方不会收到接收或已读提示。等你回复了，对方才能发第二条。聊完了，收起会话就好，对方不会收到通知。

### 02　我有空发朋友圈，就必须有空回复你的消息吗？

有时候，我有精力在群里回个表情包，却没精力接一通电话，或者认真回复一段很长的消息。

更烦的是，发完表情包我还会想，那条没回的私信怎么办？对方会不会看到我在群里说话，觉得我故意不理他？

**消息可以马上到，人可以晚点回。**

这里不公开在线时间、已读名单和「正在输入」。想不想收到手机提醒，由收消息的人决定。

### 03　我只想回个消息，怎么又开始焦虑了？

我关注的一些公众号，几乎每天都在提醒我，有人靠 AI 换了工作，有人下班后又学会了一门新技能。

看了几篇，我开始觉得自己又落后了，连今晚想早点睡都觉得有点心虚。

可我打开微信，明明只是想问朋友一句。

**晚上吃什么？**

**所以这里没有公众号推送，也没有推荐流。** 想看看大家在聊什么，可以自己点开「广场」。同一服务器上的登录用户都能看到动态和公开回复。想单独聊，点作者旁边的「留言」。广场动态和回复都不会给手机发通知。

## 在这里怎么聊

![两位朋友在群里喊橘猫同学一起玩](docs/group.png)

- **找个人。** 点右上角昵称复制聊天号。对方点「＋」给你留言。私聊和群聊分开，群聊最多 12 人。
- **想聊，没想好开场白。** 抽一张[话题纸条](docs/topics.png)，换一张、改一改，或者不发。
- **想叫橘猫一起玩。** 在聊天里输入「@橘猫同学 来个两分钟能玩完的小游戏」。没有配置 AI 时，橘猫会抽一张预写的本地灵感卡。

<details>
<summary>给橘猫同学接入自己的 AI</summary>

在「我的 AI」里选活泼、严谨、温柔或简洁，填写兼容 Chat Completions 的接口地址、模型 ID 和密钥。测试连接与正式提问都可能产生费用。

谁提问就使用谁的配置。聊天时，发给模型的用户内容只有提及标记后的本次问题，不自动附上历史。群里提问，回答也会发到群里。私事请在橘猫同学的个人会话里问。

[查看设置界面](docs/settings.png)

</details>

## 五分钟试聊

这是小范围试用的文字聊天版本。**尚未实现端到端加密，服务器管理者可以读取消息。** 请用独立测试密码和非敏感内容。[安全说明](SECURITY.md)

安装 Python 3.10 或以上版本，在 macOS 或 Linux 上运行以下命令。

```sh
git clone https://github.com/dhtm6188-dot/i-hate-wechat.git
cd i-hate-wechat
python3 -m venv .venv
.venv/bin/python -m pip install -r requirements.txt
.venv/bin/python app.py
```

打开 [本机聊天页](http://127.0.0.1:8791/)，用一个普通窗口和一个无痕窗口分别注册两个账号，试着互发消息。Mac 用户也可以双击「启动聊天.command」。

要和朋友在不同网络上聊天，请先部署同一个 HTTPS 服务。iPhone 用户可添加至主屏幕并主动开启通知。[安装、补收与自托管指南](docs/MOBILE.md)

## 你为什么讨厌微信？

[开一个 Issue](https://github.com/dhtm6188-dot/i-hate-wechat/issues/new)，讲讲你上一次打开聊天软件，明明只想说句话，最后却不得不考虑人情和分寸的经历。

不用先想解决方案。请把人名、单位和聊天细节换掉，不要上传私人聊天截图、真实号码、口令或 API 密钥。

> 技术应该让沟通更容易，让做人不那么难。

## English

I miss the days when deleting a number from my phone didn't feel like ending a friendship. I want to share a photo without having to explain why I haven't replied to every message. And when I open a chat to make dinner plans, I'd like to leave with dinner plans.

This is a self-hosted text chat app with separate private and group conversations. Send a first message without a friend request. The recipient chooses whether to reveal it. The sender gets no read receipt and can only send more after a reply. Notifications are optional. There are no recommended feeds. Run `app.py` with Python 3.10+ for local testing. See the [mobile guide](docs/MOBILE.md) for HTTPS deployment. Messages are not end-to-end encrypted.

## 许可与项目资料

源代码采用 [MIT 许可](LICENSE)。本项目独立开发，与微信及腾讯无隶属关系。上面是我个人的使用感受，项目名表达的是这段经历。许可不授予第三方商标权。

[开发与测试](docs/DEVELOPMENT.md) · [品牌标志](web/logo.svg) · [开屏图](web/sunrise.png) · [休假插画](web/holiday.png)
