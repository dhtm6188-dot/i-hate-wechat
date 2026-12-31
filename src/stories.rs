//! Twenty-one everyday dilemmas and the changes they inspired.
use super::*;
mod extra;
mod rules;
mod storage;
use rules::{Footer, AFTER, BEFORE, DIFF};

struct Scene {
    tab: &'static str,
    title: &'static str,
    turn: &'static str,
    thought: &'static str,
    rule: &'static str,
    before: &'static str,
    after: &'static str,
}
const CASES: [Scene; 22] = [
    Scene {
        tab: "一条横线",
        title: "就一条横线，",
        turn: "我想了半天。",
        thought: "她把我屏蔽了？还是删好友了？也许她只是清空了朋友圈。我连问一句都觉得尴尬。",
        rule: "每个人的聊天名片都只留联系入口。想看近况就去广场，名片上没有用来猜关系的线索。",
        before: "看不见动态，开始猜关系",
        after: "想她了，就直接说句话",
    },
    Scene {
        tab: "正在输入",
        title: "打了又删，",
        turn: "也算开口吗？",
        thought:
            "盯着「对方正在输入…」等了好久，最后什么都没等到。我也常常写了一整段，又决定明天再说。",
        rule: "按下发送之前，草稿只属于自己。聊天标题始终是对方的名字，双方都看不到输入状态。",
        before: "等一条也许不会来的消息",
        after: "想到哪儿就写到哪儿",
    },
    Scene {
        tab: "加好友",
        title: "「我是周经理，",
        turn: "通过一下。」",
        thought: "其实只需要对一下明天的会场。我不想加他，也不想当着他的面点拒绝。",
        rule: "给工作号就够了。第一条留言先封好，接收不等于回复。只有你回了，对方才能接着发。",
        before: "一件小事，先表态做好友",
        after: "只谈这件事，不建立好友关系",
    },
    Scene {
        tab: "删好友",
        title: "只是疏远了，",
        turn: "怎么像绝交？",
        thought: "一起做过项目，后来各忙各的。手指停在「删除」上，又想起他当年帮过我的忙。",
        rule:
            "收起会话只整理自己的列表。旧消息还在，想再联系，随时放回来。没有人会收到关系变更提醒。",
        before: "整理列表，却像在给关系下结论",
        after: "把这段聊天收起来就好",
    },
    Scene {
        tab: "焦虑推送",
        title: "只想约个饭，",
        turn: "怎么又落后了？",
        thought:
            "我就想问一句「晚上吃什么」。点开订阅消息，饭还没约上，已经开始担心自己明年会不会失业。",
        rule:
            "聊天列表只收对话。没有公众号推送、热榜和推荐流。想看近况就去广场，按时间看完就到底。",
        before: "一眼就被标题拽走了",
        after: "朋友的问题留在最前面",
    },
    Scene { tab:"动态与私信",title:"有空发动态，",turn:"就得回你吗？",thought:"发一张晚霞只要三秒。认真回完那一大段话，我需要一个晚上。",rule:"发布前选这条动态属于哪个身份。工作和生活各有自己的广场，不汇总最近活动。同圈的人仍能看见。",before:"一张照片，成了在线证明",after:"先选这张照片给谁看" },
    Scene { tab:"撤回消息",title:"才改一个字，",turn:"惹来三句追问。",thought:"本来只是把「七点」写成了「七天」。撤回之后，大家反而更想知道我发过什么。",rule:"发送前留五秒。你可以撤销并改写草稿，也能立即送出。已经送达的消息不会被悄悄抹去。",before:"错字没了，疑问留下了",after:"消息离开前还能改主意" },
    Scene { tab:"「在吗」",title:"「在吗？」",turn:"我该不该在？",thought:"回了「在」，好像就答应了一个还不知道是什么的请求。我只是想先听听你要说什么。",rule:"第一次联系时，给发件人一个写明来意的提示。可以用示例，也可以只打个招呼。",before:"还没开口，就得先答应有空",after:"先说来意，双方都好安排" },
    Scene { tab:"视频通话",title:"我说能聊，",turn:"没说能开视频。",thought:"我在挤地铁，一通视频打了过来。按掉怕显得不耐烦，接起来又不知道镜头该往哪儿放。",rule:"视频先发一张静默邀请。等对方愿意再接通，也可以先用文字聊。演示不会打开摄像头。",before:"一响铃，就得马上做决定",after:"先问一句，方便吗" },
    Scene { tab:"收到刷屏",title:"八十三条收到，",turn:"通知去哪了？",thought:"在群里往上翻了好久，看到所有人都能来。只有我还不知道，明天到底在哪儿集合。",rule:"把确认放回原通知下面。自愿点一下，可以取消，不向群里公布谁还没确认。",before:"重要的那句话被挤走了",after:"回应留在原消息里" },
    Scene { tab:"深夜工作",title:"凌晨一点，",turn:"明早再发吧。",thought:"深夜突然想起一件工作上的事。马上发怕把人吵醒，等睡一觉我自己又忘了。",rule:"工作号深夜默认预约到下个工作时段。标清时间，送出前可以取消，真有急事也能改成立即发送。",before:"发件人的深夜，变成两个人的深夜",after:"把想到和送达分开" },
    Scene { tab:"临时群",title:"散会两年了，",turn:"我还在群里。",thought:"当初为了找会场临时拉的群，最近又开始发优惠券了。点退出之前，我还在想谁会注意到。",rule:"建临时群时约好结束日。到期自动移到归档，不用一个个退群。旧资料仍然可以翻看。",before:"活动有终点，群却没有",after:"让临时的群自然结束" },
    Scene { tab:"入群邀请",title:"都欢迎我了，",turn:"我答应了吗？",thought:"刚打开手机，发现自己已经在相亲群里。群主还热情地介绍了我。我连拒绝的机会都错过了。",rule:"邀请先私下送达。看清群名、用途和人数再决定。只有点加入才出现在成员列表，忽略也不发群通知。",before:"被欢迎的时候已经进了群",after:"先决定要不要来" },
    Scene { tab:"点错会话",title:"明明点了小满，",turn:"怎么是工作群？",thought:"正要点第一行，新消息让列表跳了一下。「想你了」三个字，差点发给一百二十八个人。",rule:"按下时记住会话，抬手时即使列表重排也打开原来的人。进入群聊时，输入框旁标明群名和人数。",before:"抬手时，第一行换了人",after:"列表能动，目标不变" },
    Scene { tab:"临时号码",title:"只买了张桌子，",turn:"要联系一辈子？",thought:"送货师傅要个联系方式，好在楼下碰头。事情十分钟就办完了，号码却一直留着。",rule:"给这件事一个七天有效的临时号。双方都看得到期限。到期就停止新联系，售后仍可走订单。",before:"一次送货，留下长期联系",after:"给联系方式约个到期日" },
    Scene { tab:"免打扰",title:"已经免打扰，",turn:"红点还追着我。",thought:"声音确实没了，列表顶上的数字还在涨。睡前我又打开那个群，只为了消掉一个红点。",rule:"静音时可以一起隐藏未读数。消息仍然留在群里，想看的时候再主动展开。",before:"安静下来的是铃声",after:"不必为了消红点而点开" },
    Scene { tab:"回复压力",title:"我只想回一句，",turn:"不想聊一晚上。",thought:"「地址收到了。」四个字已经打好。我盯着发送键，怕这一按就要陪聊到睡前。",rule:"回复时可以顺手把这段会话静音一小时。只有自己看得见，随时能恢复，不替你向对方解释。",before:"回了一句，就得一直守着",after:"一句话也能是完整的交流" },
    Scene { tab:"点赞名单",title:"你给他点赞了，",turn:"怎么没给我？",thought:"我明明只是喜欢那张照片。后来每划过一条动态，都要想一下谁和谁是共同好友。",rule:"点赞作为私下回应，只给作者看。不公开名单，也不挂一个可供比较的总数。",before:"一次喜欢，变成一份名单",after:"把喜欢只说给作者听" },
    Scene { tab:"头像自由",title:"换个头像，",turn:"还要想想领导。",thought:"我很喜欢那张戴着夸张墨镜的旅行照。可明早九点，我就得顶着这张脸进项目群。",rule:"生活号和工作号各用自己的头像和昵称。换之前标明影响哪个身份，另一边保持原样。",before:"一个头像应付所有场合",after:"工作照和度假照都能留下" },
    Scene { tab:"屏幕共享",title:"共享的是屏幕，",turn:"还有我的私信？",thought:"我正在投影汇报，家人的一句私事突然弹到了右上角。关掉通知的那一秒，全场都看完了。",rule:"演示模式隐藏本应用的通知正文、头像和会话预览，结束后再恢复。其他应用的通知仍由系统管理。",before:"一条私信，整个会议室都看见",after:"投影上只留下汇报内容" },
    Scene {
        tab:"手机存储",
        title:"聊了几年天，",
        turn:"占了几十 GB。",
        thought:"我想拍张新照片，手机却说空间不足。我的微信已经占了几十 GB。群里的视频我舍得删，可家人发来的那段语音呢？",
        rule:"先列出缓存和重复副本，勾选后预览能腾出多少空间。聊天记录和唯一的原件始终保留。",
        before:"我想腾点空间，又怕删错东西",
        after:"先看清会删什么，再决定",
    },
    Scene {
        tab:"原画质",
        title:"拍得很清楚，",
        turn:"发出去就糊了？",
        thought:"傍晚拍到三只鸟从湖面掠过。朋友在朋友圈看了半天，问我，哪儿有鸟？我又把原图私发了一遍。",
        rule:"广场先显示小图，想看细节再打开原图。视频也保留原文件，点播放才加载。发一次就够了。",
        before:"放大了，还是看不清",
        after:"预览省流量，原件留细节",
    },
];
#[derive(Default)]
pub(super) struct Show {
    index: usize,
    revised: bool,
    draft_open: bool,
    paused: bool,
    received: Option<Letter>,
    board: bool,
    extra: extra::Experiments,
}
impl Model {
    pub(super) fn open_story(&mut self, cmd: &str) {
        // The home page has no composer. Its empty input must not overwrite a saved draft.
        self.story.draft_open = false;
        self.page = Stories;
        self.scene_action(cmd, "");
    }
    pub(super) fn scene_action(&mut self, cmd: &str, text: &str) {
        let show = &mut self.story;
        if show.index == 1 && show.draft_open {
            self.desk.rooms[0].draft = text.chars().take(500).collect()
        }
        let to = match cmd {
            "prev-scene" => Some((show.index + CASES.len() - 1) % CASES.len()),
            "next-scene" => Some((show.index + 1) % CASES.len()),
            _ => cmd
                .strip_prefix("scene-")
                .and_then(|s| s.parse::<usize>().ok())
                .filter(|i| *i < CASES.len()),
        };
        if show.index >= 5 {
            show.extra.update(
                show.index + 1,
                cmd,
                text,
                to.is_some() || matches!(cmd, "home" | "plaza" | "chat" | "before"),
            );
        }
        if let Some(i) = to {
            show.index = i;
            show.revised = false;
            show.draft_open = false;
            show.board = false;
            return;
        }
        match cmd {
            "before" => {
                show.revised = false;
                show.draft_open = false
            }
            "after" => show.revised = true,
            "edit-draft" if show.index == 1 => {
                show.draft_open = true;
                show.paused = false
            }
            "save-draft" if show.index == 1 => {
                show.draft_open = false;
                show.paused = true
            }
            "seal-accept" if show.index == 2 && show.received.is_none() => {
                show.received = Some(Accepted)
            }
            "seal-ignore" if show.index == 2 && show.received.is_none() => {
                show.received = Some(Ignored)
            }
            "seal-block" if show.index == 2 && show.received.is_none() => {
                show.received = Some(Blocked)
            }
            "seal-restore" if show.index == 2 => show.received = None,
            "tidy" if show.index == 3 => self.desk.rooms[1].archived = true,
            "untidy" if show.index == 3 => self.desk.rooms[1].archived = false,
            "see-board" if show.index == 4 => show.board = true,
            "leave-board" if show.index == 4 => show.board = false,
            _ => {}
        }
    }
    pub(super) fn scenes(&self) -> String {
        let n = self.story.index;
        let c = &CASES[n];
        let mut html = String::from(
            "<div class='tourbar'><div class='scene-tabs' role='group' aria-label='本组场景'>",
        );
        let group = (n / 5 * 5).min(CASES.len().saturating_sub(5));
        for (i, s) in CASES.iter().enumerate().skip(group).take(5) {
            write!(
                html,
                "<button data-act='scene-{i}' aria-pressed='{}'><span>{:02}</span><b>{}</b></button>",
                i == n,
                i + 1,
                s.tab
            )
            .unwrap();
        }
        html += "</div><label class='directory'>全部 22 幕 ⌄<select aria-label='跳到任一场景'>";
        for (i, s) in CASES.iter().enumerate() {
            write!(
                html,
                "<option value='scene-{i}' {}>{:02}　{}</option>",
                if i == n { "selected" } else { "" },
                i + 1,
                s.tab
            )
            .unwrap();
        }
        html += "</select></label></div>";
        let side = if self.story.revised { " revised" } else { "" };
        let next = if n + 1 == CASES.len() {
            "回到第一个"
        } else {
            "下一个瞬间"
        };
        write!(html,"<section class='gallery{side}'><div class='story'><div class='kicker'>{:02} <span>/ 22</span></div><h1>{}<br><em>{}</em></h1><p class='thought'>{}</p><div class='change'><h3>我们想这样改</h3><p>{}</p></div>",n+1,c.title,c.turn,c.thought,c.rule).unwrap();
        let (removed, added) = DIFF[n];
        write!(html,"<div class='patch' aria-label='Rust 原型规则对比'><div><b>Rust · 规则对比</b><span>情境建模，非微信源码</span></div><code class='removed'>− {}</code><code class='added'>+ {}</code>",esc(removed),esc(added)).unwrap();
        if n == 0 {
            let css = include_str!("../ui/scenes.css")
                .lines()
                .filter(|l| l.starts_with(".lonely-line"))
                .collect::<Vec<_>>()
                .join("\n");
            write!(html,"<details><summary>这条横线怎么画？</summary><small>红色是原型中画线的 HTML 和 CSS。绿色是同一位置的联系按钮。</small><code class='removed'>{}\n{}</code><code class='added'>{}</code></details>",esc(LINE),esc(&css),esc(&contact_button())).unwrap();
        }
        html += "</div></div>";
        write!(html,"<div class='scene-steps'><button data-act='prev-scene' aria-label='上一个瞬间'>←</button><button data-act='next-scene'>{next} <span>→</span></button></div>").unwrap();
        html += "<div class='compare' role='group' aria-label='切换前后对比'>";
        write!(html,"<button data-act='before' aria-pressed='{}'>熟悉的场景</button><button data-act='after' aria-pressed='{}'>我们的改法</button></div>",!self.story.revised,self.story.revised).unwrap();
        for old in [true, false] {
            let (class, label, caption) = if old {
                ("old", "熟悉的场景", c.before)
            } else {
                ("new", "我们的改法", c.after)
            };
            write!(html,"<section class='sample {class}'><h2>{label}</h2><div class='phone scene{n}'><div class='sbar' aria-hidden='true'><b>9:41</b><i></i><svg width='49' height='12' viewBox='0 0 49 12'><path d='M1 10V8h2v2zm4 0V6h2v4zm4 0V4h2v6zm4 0V2h2v8zm4-6Q23-2 29 4l-2 2q-4-4-8 0zm3 3q3-3 6 0l-3 3zM32 2h14v8H32zm15 2h1v4h-1z' fill='currentColor'/></svg></div>{}<div class='indicator'></div></div><p class='caption'>{caption}</p></section>",self.phone(old)).unwrap();
        }
        html += "</section><aside class='invite'><div><b>第 23 个瞬间，留给你。</b><p>哪一次，你明明只想说句话，却在屏幕前犹豫了很久？</p></div><a target='_blank' rel='noopener noreferrer' href='https://github.com/dhtm6188-dot/i-hate-wechat/issues/new?template=moment-23.yml'>去 GitHub 投稿 ↗</a></aside>";
        html
    }
    fn phone(&self, old: bool) -> String {
        let r = if old { &BEFORE } else { &AFTER };
        match self.story.index {
            0 => profile(
                r.profile_footer == Footer::TimelineLine,
                &self.desk.rooms[0].number,
            ),
            1 => self.typing(r.show_typing),
            2 => self.intro(r.require_friendship),
            3 => self.tidy(r.delete_contact),
            4 => self.feed(r.show_subscriptions),
            n => self
                .story
                .extra
                .render(n + 1, r, &self.desk.rooms[12].number),
        }
    }
    fn typing(&self, old: bool) -> String {
        let title = if old {
            "对方正在输入<span class='dots'>…</span>"
        } else {
            "小满"
        };
        let mut s = top(title);
        s += "<div class='exchange'><time>晚上 8:16</time>";
        s += &line(0, "周六去看海吗？", false);
        s += &line(7, "好啊，几点出发？", true);
        if old {
            s+="</div><div class='ghost-input'><span>◉</span><i></i><span>☺</span><span>⊕</span></div>";
        } else if self.story.draft_open {
            write!(s,"</div><div class='draft-editor'><textarea aria-label='私人草稿' maxlength='500' placeholder='比如：我可能要晚一点到…'>{}</textarea>{}</div>",esc(&self.desk.rooms[0].draft),button("save-draft","存好，晚点再说","mini")).unwrap()
        } else {
            if self.story.paused || !self.desk.rooms[0].draft.is_empty() {
                let t = if self.desk.rooms[0].draft.is_empty() {
                    "草稿已清空".to_string()
                } else {
                    format!("草稿 · {}", esc(&self.desk.rooms[0].draft))
                };
                write!(s, "<div class='saved'>{t}</div>").unwrap();
            }
            s += "</div><div class='p-actions'>";
            s += &button(
                "edit-draft",
                if self.desk.rooms[0].draft.is_empty() {
                    "试着写几句"
                } else {
                    "继续写草稿"
                },
                "mini",
            );
            s += "<small>写了又删，也只有你知道</small></div>";
        }
        s
    }
    fn intro(&self, old: bool) -> String {
        if old {
            return format!("{}<div class='contact'>{}<div><b>周经理</b><small>来自群聊「会务组」</small></div></div><div class='request-text'>我是周经理，通过一下。</div><div class='settings-row'>设置备注和标签 <span>›</span></div><div class='ghost-accept'>通过朋友验证</div>",top("朋友验证"),avatar(5));
        }
        let mut s = top("初次来信");
        write!(s,"<div class='contact'>{}<div><b>周经理</b><small>发给我的工作号 · {}</small></div></div>",avatar(5),self.desk.own_numbers[1]).unwrap();
        s += "<div class='envelope'>";
        match self.story.received {
            Some(Accepted) => {
                s+="<div class='request-text'>明天还是在二楼签到吗？我让同事提前过去摆桌子。</div><p>你已接收，对方收不到提示。<br>不回复也没关系。</p>";
                s += &button("seal-restore", "重新体验", "minor")
            }
            Some(choice) => {
                s += if choice == Ignored {
                    "<b>来信已忽略</b>"
                } else {
                    "<b>已阻止联系</b>"
                };
                s += "<p>正文仍然隐藏。</p>";
                s += &button(
                    "seal-restore",
                    if choice == Ignored {
                        "移回来信"
                    } else {
                        "解除阻止"
                    },
                    "minor",
                )
            }
            None => {
                s+="<svg viewBox='0 0 44 36' width='48' aria-hidden='true'><rect x='2' y='3' width='40' height='30' rx='7' fill='#fff0f2' stroke='#f88092'/><path d='M4 7L22 21 40 7' stroke='#ef0030' stroke-width='2' fill='none'/></svg><p>同意接收后才能看到内容。<br>看完不必回复。</p>";
                s += &button("seal-accept", "同意接收", "mini");
                s += "<div>";
                s += &button("seal-ignore", "忽略", "minor");
                s += &button("seal-block", "阻止", "minor");
                s += "</div>"
            }
        }
        s += "</div>";
        s
    }
    fn tidy(&self, old: bool) -> String {
        if old {
            return format!("{}<div class='contact'>{}<b>陈一</b></div><div class='settings-row'>设置朋友权限 <span>›</span></div><div class='settings-row'>加入黑名单 <span>○</span></div><div class='shade'><div class='sheet'><small>确定要删除联系人「陈一」吗？</small><b>删除联系人</b><strong>取消</strong></div></div>",top("资料设置"),avatar(1));
        }
        if self.desk.rooms[1].archived {
            format!("{}<div class='tidied'><span>✓</span><b>已从最近聊天收起</b><p>对方不会收到提示。<br>在「已收起」里还能找到陈一。</p>{}</div>",top("已收起"),button("untidy","放回列表","minor"))
        } else {
            format!("{}<div class='exchange'><time>去年 6 月 18 日</time>{}{}</div><div class='p-actions'>{}<small>保留记录，仅整理我的列表</small></div>",top("陈一"),line(7,"谢谢你帮我改完那份方案。",true),line(1,"小事！下次见。",false),button("tidy","收起会话","mini"))
        }
    }
    fn feed(&self, old: bool) -> String {
        if !old && self.story.board {
            return format!("{}<div class='paper-post'><b>小满</b><p>江边有人拉大提琴。摘下耳机，听完了一整首。</p></div><div class='paper-post'><b>阿南</b><p>散步走错两条街，发现了一家好吃的面馆。</p></div><div class='p-actions'><small>今天的近况看完了</small>{}</div>",top("广场"),button("leave-board","回去聊天","minor"));
        }
        let mut s = top(if old { "消息" } else { "个人聊天" });
        if old {
            s+="<div class='subscription'><div><i>订</i>订阅号消息 <span>12</span></div><strong>明年的 AI 会比今年<br>可怕 10 倍？</strong><small>虚构标题 · 情境演绎</small></div>";
        }
        s += &row(0, "晚上吃什么？", "18:42");
        if !self.desk.rooms[1].archived {
            s += &row(1, "上次借你的书，读完再还就好。", "昨天")
        }
        if !old {
            s += "<div class='p-actions'><small>没有更多消息了</small>";
            s += &button("see-board", "自己去逛广场 ↗", "minor");
            s += "</div>"
        }
        s
    }
}
fn top(name: &str) -> String {
    format!("<div class='p-top'><span aria-hidden='true'>‹</span><b>{name}</b><i aria-hidden='true'>•••</i></div>")
}
fn row(id: usize, text: &str, when: &str) -> String {
    format!(
        "<div class='contact'>{}<div><b>{}</b><small>{text}</small></div><time>{when}</time></div>",
        avatar(id),
        NAMES[id]
    )
}
fn line(id: usize, msg: &str, mine: bool) -> String {
    let cls = if mine { "out" } else { "in" };
    format!(
        "<div class='msg {cls}'>{}<span>{msg}</span></div>",
        avatar(id)
    )
}
const LINE: &str = "<div class='lonely-line' aria-label='动态列表里只有一条横线'></div>";
fn contact_button() -> String {
    button("personal", "发消息", "mini")
}
fn profile(old: bool, number: &str) -> String {
    let mut s = String::from("<div class='landscape'>");
    // Keep gradient references local to each illustration, even when the other one is hidden.
    let art = include_str!("../ui/lake.svg");
    if old {
        s += art
    } else {
        s += &art
            .replace("id=\"", "id=\"new-")
            .replace("url(#", "url(#new-")
    }
    s += &top(if old { "" } else { "聊天名片" });
    s += "</div><div class='profile-name'>小满";
    s += &avatar(0);
    s += "</div>";
    if old {
        s += LINE
    } else {
        s += &format!("<div class='profile-meta'>用户号　{number}</div><div class='p-actions'>");
        s += &contact_button();
        s += "</div>"
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn overview_links_open_the_correct_scene_without_losing_drafts() {
        let mut m = Model::default();
        m.apply("home", "");
        for i in 0..CASES.len() {
            m.apply(&format!("scene-{i}"), "");
            assert!(m.page == Stories);
            assert_eq!(m.story.index, i);
            m.apply("home", "");
        }
        m.apply("scene-1", "");
        m.apply("edit-draft", "");
        m.apply("home", "想好再说");
        m.apply("scene-3", "");
        assert_eq!(m.desk.rooms[0].draft, "想好再说");
    }
    #[test]
    fn complete_tour_returns_to_profile() {
        let mut m = Model::default();
        assert_eq!(CASES.len(), DIFF.len());
        for c in &CASES {
            let html = m.render();
            assert!(html.contains(c.title));
            assert!(html.contains(c.before));
            assert!(html.contains(c.after));
            m.apply("next-scene", "");
        }
        assert_eq!(m.story.index, 0);
        m.apply("prev-scene", "");
        assert_eq!(m.story.index, CASES.len() - 1);
    }
    #[test]
    fn hidden_until_consent() {
        let mut m = Model::default();
        m.apply("scene-2", "");
        for cmd in [
            "after",
            "seal-ignore",
            "seal-accept",
            "seal-restore",
            "seal-block",
            "seal-restore",
        ] {
            m.apply(cmd, "");
            assert!(!m.render().contains("二楼签到"));
        }
        m.apply("seal-accept", "");
        assert!(m.render().contains("二楼签到"));
        m.apply("reset", "");
        assert!(m.story.received.is_none());
    }
    #[test]
    fn drafted_text_stays_local_and_archive_preserves_messages() {
        let mut m = Model::default();
        let old = m.desk.rooms[0].messages.clone();
        m.apply("scene-1", "");
        m.apply("edit-draft", "");
        m.apply("save-draft", "<草稿>");
        assert!(m.render().contains("&lt;草稿&gt;"));
        assert!(!m.phone(false).contains("正在输入"));
        m.apply("scene-3", "");
        m.apply("tidy", "");
        assert!(m.desk.rooms[1].archived);
        m.apply("untidy", "");
        assert!(!m.desk.rooms[1].archived);
        assert_eq!(old, m.desk.rooms[0].messages);
        m.apply("personal", "");
        assert_eq!(m.desk.rooms[0].draft, "<草稿>");
    }
    #[test]
    fn anxiety_headline_only_in_fictional_example() {
        let mut m = Model::default();
        m.apply("scene-4", "");
        assert!(m.phone(true).contains("虚构标题"));
        for cmd in ["after", "see-board", "leave-board"] {
            m.apply(cmd, "");
            assert!(!m.phone(false).contains("10 倍"));
        }
    }
}
