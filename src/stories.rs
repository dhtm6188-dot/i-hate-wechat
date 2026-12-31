//! Five small, interactive alternatives to familiar social pressures.
use super::*;

struct Scene {
    tab: &'static str,
    title: &'static str,
    turn: &'static str,
    thought: &'static str,
    rule: &'static str,
    before: &'static str,
    after: &'static str,
}
const CASES: [Scene; 5] = [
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
];
#[derive(Default)]
pub(super) struct Show {
    index: usize,
    revised: bool,
    draft_open: bool,
    paused: bool,
    received: Option<Letter>,
    board: bool,
}
impl Model {
    pub(super) fn scene_action(&mut self, cmd: &str, text: &str) {
        let show = &mut self.story;
        if show.index == 1 && show.draft_open {
            self.drafts[0] = text.chars().take(500).collect()
        }
        let to = match cmd {
            "prev-scene" => Some((show.index + CASES.len() - 1) % CASES.len()),
            "next-scene" => Some((show.index + 1) % CASES.len()),
            _ => cmd
                .strip_prefix("scene-")
                .and_then(|s| s.parse::<usize>().ok())
                .filter(|i| *i < CASES.len()),
        };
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
            "tidy" if show.index == 3 => self.archived[1] = true,
            "untidy" if show.index == 3 => self.archived[1] = false,
            "see-board" if show.index == 4 => show.board = true,
            "leave-board" if show.index == 4 => show.board = false,
            _ => {}
        }
    }
    pub(super) fn scenes(&self) -> String {
        let n = self.story.index;
        let c = &CASES[n];
        let mut html = String::from("<div class='scene-tabs' role='group' aria-label='选择场景'>");
        for (i, s) in CASES.iter().enumerate() {
            write!(
                html,
                "<button data-act='scene-{i}' aria-pressed='{}'><span>0{}</span>{}</button>",
                i == n,
                i + 1,
                s.tab
            )
            .unwrap();
        }
        let side = if self.story.revised { " revised" } else { "" };
        let next = if n == 4 {
            "回到第一个"
        } else {
            "下一个瞬间"
        };
        write!(html,"</div><section class='gallery{side}'><div class='story'><div class='kicker'>0{} <span>/ 05</span></div><h1>{}<br><em>{}</em></h1><p class='thought'>{}</p><div class='change'><h3>我们想这样改</h3><p>{}</p></div></div>",n+1,c.title,c.turn,c.thought,c.rule).unwrap();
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
        html += "</section>";
        html
    }
    fn phone(&self, old: bool) -> String {
        match self.story.index {
            0 => profile(old),
            1 => self.typing(old),
            2 => self.intro(old),
            3 => self.tidy(old),
            _ => self.feed(old),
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
            write!(s,"</div><div class='draft-editor'><textarea aria-label='私人草稿' maxlength='500' placeholder='比如：我可能要晚一点到…'>{}</textarea>{}</div>",esc(&self.drafts[0]),button("save-draft","存好，晚点再说","mini")).unwrap()
        } else {
            if self.story.paused || !self.drafts[0].is_empty() {
                let t = if self.drafts[0].is_empty() {
                    "草稿已清空".to_string()
                } else {
                    format!("草稿 · {}", esc(&self.drafts[0]))
                };
                write!(s, "<div class='saved'>{t}</div>").unwrap();
            }
            s += "</div><div class='p-actions'>";
            s += &button(
                "edit-draft",
                if self.drafts[0].is_empty() {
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
        write!(s,"<div class='contact'>{}<div><b>周经理</b><small>发给我的工作号 · 8016</small></div></div>",avatar(5)).unwrap();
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
        if self.archived[1] {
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
        if !self.archived[1] {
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
fn profile(old: bool) -> String {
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
        s += "<div class='lonely-line' aria-label='动态列表里只有一条横线'></div>"
    } else {
        s += "<div class='profile-meta'>聊天号　6028</div><div class='p-actions'>";
        s += &button("personal", "发消息", "mini");
        s += "</div>"
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn complete_tour_returns_to_profile() {
        let mut m = Model::default();
        for c in &CASES {
            let html = m.render();
            assert!(html.contains(c.title));
            assert!(html.contains(c.before));
            assert!(html.contains(c.after));
            m.apply("next-scene", "");
        }
        assert_eq!(m.story.index, 0);
        m.apply("prev-scene", "");
        assert_eq!(m.story.index, 4);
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
        let old = m.messages.clone();
        m.apply("scene-1", "");
        m.apply("edit-draft", "");
        m.apply("save-draft", "<草稿>");
        assert!(m.render().contains("&lt;草稿&gt;"));
        assert!(!m.phone(false).contains("正在输入"));
        m.apply("scene-3", "");
        m.apply("tidy", "");
        assert!(m.archived[1]);
        m.apply("untidy", "");
        assert!(!m.archived[1]);
        assert_eq!(old, m.messages);
        m.apply("personal", "");
        assert_eq!(m.drafts[0], "<草稿>");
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
