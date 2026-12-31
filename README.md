# I Hate WeChat

**我讨厌微信。我喜欢聊天。**

看到朋友圈只剩一条横线，我想了半天，也没敢问她。后来我想，如果聊天名片上从来就没有朋友圈入口呢？

我们把五个让人犯难的瞬间做成了一个 **Rust + WebAssembly 离线原型**。同一个人，同一件事，换一条产品规则，看看心里的负担会不会少一点。

**[下载离线原型](https://github.com/dhtm6188-dot/i-hate-wechat/archive/refs/heads/main.zip) · [看 15 个候选瞬间](#候选瞬间) · [贡献第六个瞬间](https://github.com/dhtm6188-dot/i-hate-wechat/issues/new?template=sixth-moment.yml) · [看看其他人的提案](https://github.com/dhtm6188-dot/i-hate-wechat/issues)**

解压后双击根目录的 `index.html`。电脑上按左右方向键切换场景，手机上点「熟悉的场景」和「我们的改法」对照看。熟悉的场景是静态演绎，改过的界面可以动手试。无需注册，不用启动服务器。

## 01　就一条横线，我想了半天。

她把我屏蔽了？我们什么时候疏远的？也许她只是清空了朋友圈。一条横线说明不了什么，我却已经把上次聊天翻了一遍。

![小满的动态页只剩一条横线。改过的聊天名片保留聊天号和发消息入口。](docs/scenes/0.png)

**试试看**　点小满名片上的「发消息」。想联系她就说句话，想看近况再去广场。每个人的聊天名片都一样，不暗示谁能看什么。

## 02　打了又删，也算开口吗？

看着「对方正在输入…」等了半天，最后什么都没等到。换成我，也常常写了一大段，又决定明天再说。

![左边的聊天标题显示对方正在输入，右边保留小满的名字，可以单独保存自己的草稿。](docs/scenes/1.png)

**试试看**　写半句「其实我那天……」，点「存好，晚点再说」。回到小满的会话，字还在输入框里。发送之前，双方都看不到彼此的输入状态。

## 03　「我是周经理，通过一下。」

我只需要和他确认明天的会场。可他就站在旁边，我怎么当面点拒绝？

![左边是周经理的好友验证。右边是发给工作号的初次来信，可以同意接收、忽略或阻止。](docs/scenes/2.png)

**试试看**　先忽略来信，再把它移回来。正文依然封着。点「同意接收」才能看，看完可以不回。只有你回复，对方才能接着发。

## 04　只是疏远了，怎么像绝交？

和陈一一起做过项目，后来各忙各的。手指停在「删除」上，又想起他当年帮过我的忙。

![左边弹出删除联系人确认框，右边可以收起会话，保留聊天记录。](docs/scenes/3.png)

**试试看**　收起这段会话，去「聊天 → 生活 → 已收起」找陈一。以前的话还在，想聊的时候随时放回来。整理自己的列表，不用让另一个人知道。

## 05　只想约个饭，怎么又落后了？

点开手机打算问一句「晚上吃什么」，先看到一篇讲 AI 有多可怕的推文。饭还没约上，已经开始担心自己明年会不会失业。

![左边的虚构焦虑标题挤在订阅消息里，右边把朋友的晚饭邀约放在第一位。](docs/scenes/4.png)

**试试看**　只有对话留在聊天列表。主动点开广场，按时间读完两条近况，就真的到底了。

## 候选瞬间

**发一张照片只需要三秒钟。认真回复一个人，有时候需要一整个晚上。**

下面这 15 个瞬间，哪一个你也经历过？前五幕已经可以动手试。06 到 20 是方便讨论的编号，下一幕还没定。

<table>
  <thead>
    <tr><th align="left" width="184">那一刻</th><th align="left" width="315">心里那句话</th><th align="left" width="336">想试的改法</th></tr>
  </thead>
  <tbody>
    <tr>
      <td align="justify" valign="top"><strong>06&ensp;发动态没回私信</strong></td>
      <td align="justify" valign="top">有空发张照片，就必须有空回你吗？</td>
      <td align="justify" valign="top">工作生活分开，不推送个人活动记录。</td>
    </tr>
    <tr>
      <td align="justify" valign="top"><strong>07&ensp;撤回了一条消息</strong></td>
      <td align="justify" valign="top">改个错字，怎么都来问我撤了什么？</td>
      <td align="justify" valign="top">发送前留几秒反悔，撤销后回到草稿。</td>
    </tr>
    <tr>
      <td align="justify" valign="top"><strong>08&ensp;一句「在吗？」</strong></td>
      <td align="justify" valign="top">你先说是什么事，我再决定在不在。</td>
      <td align="justify" valign="top">首次联系时，提示对方直接说清来意。</td>
    </tr>
    <tr>
      <td align="justify" valign="top"><strong>09&ensp;突然的视频通话</strong></td>
      <td align="justify" valign="top">答应跟你聊天，就等于同意开视频？</td>
      <td align="justify" valign="top">先发静默邀请，由我决定要不要接通。</td>
    </tr>
    <tr>
      <td align="justify" valign="top"><strong>10&ensp;满屏的「收到」</strong></td>
      <td align="justify" valign="top">八十三条「收到」，原通知去哪了？</td>
      <td align="justify" valign="top">在原通知下自愿确认，回应折叠显示。</td>
    </tr>
    <tr>
      <td align="justify" valign="top"><strong>11&ensp;凌晨一点的领导</strong></td>
      <td align="justify" valign="top">你睡不着，为什么我也得跟着熬夜？</td>
      <td align="justify" valign="top">深夜的工作消息默认等上班后再送达。</td>
    </tr>
    <tr>
      <td align="justify" valign="top"><strong>12&ensp;不敢退出的老群</strong></td>
      <td align="justify" valign="top">活动结束两年了，我还得留在这儿？</td>
      <td align="justify" valign="top">临时群约定结束日期，到期自动归档。</td>
    </tr>
    <tr>
      <td align="justify" valign="top"><strong>13&ensp;被拉进了陌生群</strong></td>
      <td align="justify" valign="top">大家都在欢迎我，可我答应要来吗？</td>
      <td align="justify" valign="top">先私下邀请，确认加入才进成员列表。</td>
    </tr>
    <tr>
      <td align="justify" valign="top"><strong>14&ensp;突然跳动的列表</strong></td>
      <td align="justify" valign="top">点的明明是女友，怎么进了工作群？</td>
      <td align="justify" valign="top">按下时锁定会话，显示群名和总人数。</td>
    </tr>
    <tr>
      <td align="justify" valign="top"><strong>15&ensp;临时联系变永久</strong></td>
      <td align="justify" valign="top">买次家具，就得一直留着联系方式？</td>
      <td align="justify" valign="top">临时聊天号到期失效，双方可见期限。</td>
    </tr>
    <tr>
      <td align="justify" valign="top"><strong>16&ensp;免打扰还有红点</strong></td>
      <td align="justify" valign="top">都说了免打扰，怎么还得挨个点掉？</td>
      <td align="justify" valign="top">红点和未读数可一起隐藏，按需展开。</td>
    </tr>
    <tr>
      <td align="justify" valign="top"><strong>17&ensp;不敢回第一句话</strong></td>
      <td align="justify" valign="top">我只想回一句，没想陪你聊一晚上。</td>
      <td align="justify" valign="top">回复后可暂时静音，自己定恢复时间。</td>
    </tr>
    <tr>
      <td align="justify" valign="top"><strong>18&ensp;朋友圈点赞政治</strong></td>
      <td align="justify" valign="top">给他点了赞，为什么没给我点一个？</td>
      <td align="justify" valign="top">不公开点赞名单，只有发布者能看见。</td>
    </tr>
    <tr>
      <td align="justify" valign="top"><strong>19&ensp;换头像也得犹豫</strong></td>
      <td align="justify" valign="top">我喜欢这张照片，可领导会怎么想？</td>
      <td align="justify" valign="top">生活号和工作号各用一套头像和昵称。</td>
    </tr>
    <tr>
      <td align="justify" valign="top"><strong>20&ensp;共享屏幕弹私信</strong></td>
      <td align="justify" valign="top">完了，全公司都看见我妈的消息了。</td>
      <td align="justify" valign="top">演示模式隐藏通知正文、头像和预览。</td>
    </tr>
  </tbody>
</table>

[看看每个改法还可能带来什么问题 →](docs/next-moments.md)

## 第六个互动场景，留给你

**上一次，你明明只想说句话，却在屏幕前犹豫了多久？**

可以从上面挑一个编号，讲讲你碰到的版本。也可以写一件我们完全没想到的事。只要说清当时发生了什么、你为什么为难，就很有价值。不用会 Rust，也不用提前想好解决方案。

[**贡献第六个瞬间 →**](https://github.com/dhtm6188-dot/i-hate-wechat/issues/new?template=sixth-moment.yml)

Issue 是公开的，请用化名和改写过的对话，不要贴真实聊天截图、号码、单位或密钥。想动手改界面，也欢迎带上前后对比和体验步骤，提交 Pull Request。

## 还能试什么？

- 在「聊天」里给小满写半句草稿，再切到工作号。私聊、群聊、广场和草稿都按场景分开。
- 在生活号的广场找到阿南，给他留一句话。发完第一条，输入框就收起来了。
- 找「橘猫同学」换一种语气，在群里输入「@橘猫同学」。回答来自本地预写示例。

## 原型边界

人物、对话和新闻标题均为虚构。横线那一幕写的是看到空白时的猜测，不能据此判断他人的隐私设置。所有示例都打包在本地文件里，包括未展开的留言。请勿输入敏感信息。

当前版本没有真实账户、跨设备通信、消息投递、远程存储或 AI 调用。刷新或重置会清空本页体验。[旧版 Python 联网实验](https://github.com/dhtm6188-dot/i-hate-wechat/tree/legacy/python-chat)保留在独立分支，和这个离线原型分开。

## 本地开发

只体验原型可以直接打开根目录的 [index.html](index.html)。修改代码需要 Rust 工具链和 WebAssembly 标准库。没有第三方 Rust 依赖，也不需要 npm。

```sh
rustup target add wasm32-unknown-unknown
cargo test --locked --offline
cargo run --locked --offline --bin package
```

- [src/stories.rs](src/stories.rs) 定义五幕场景、文案和对照操作。
- [src/lib.rs](src/lib.rs) 管理身份、会话、留言、草稿与示例回复。
- [ui](ui) 提供界面、样式和连接浏览器与 WebAssembly 的 JavaScript。
- [package.rs](package.rs) 编译 Rust，把界面、图片和 WebAssembly 打包进单个 HTML 文件。修改后请重新生成根目录的 `index.html`，并按[离线验收清单](docs/check.md)检查。

代码使用 [MIT 许可](LICENSE)。这是独立的产品设计实验，与微信及腾讯没有隶属关系。项目名表达个人使用感受。
