//! Offline concept. All state belongs to one temporary page, including drafts.
mod stories;
use std::cell::RefCell;
use std::fmt::Write;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Letter {
    Sealed,
    Ignored,
    Blocked,
    Accepted,
    Replied,
}
#[derive(Clone, Copy, PartialEq)]
enum Page {
    Home,
    Chats,
    Plaza,
    Stories,
}
#[derive(Clone, Copy, PartialEq)]
enum Tab {
    Direct,
    Groups,
    Inbox,
    Archive,
}
use {Letter::*, Page::*, Tab::*};

const NOTE: usize = 3;
const OUT: usize = 8;
const CAT: usize = 2;
const NAMES: [&str; 9] = [
    "小满",
    "陈一",
    "橘猫同学",
    "阿哲",
    "周六去看海",
    "周老师",
    "项目小组",
    "林可",
    "阿南",
];
const WHEN: [&str; 9] = [
    "18:42", "昨天", "周一", "17:20", "18:20", "16:30", "14:05", "昨天", "",
];
const REPLIES: [&str; 3] = [
    "来玩「三张照片」吧！出门散个步，各自拍下最像夏天的三样东西。回来再猜对方拍的是哪条街。",
    "可以试试散步摄影。先定一个主题，比如夏天。各自拍三张照片，回来后交换，再说说选择的理由。",
    "要不要一起出去走一小段？遇见喜欢的光，就停下来拍张照。没有拍到也没关系。",
];
struct Model {
    page: Page,
    story: stories::Show,
    work: bool,
    tab: Tab,
    room: Option<usize>,
    detail: bool,
    letter: Letter,
    started: bool,
    archived: [bool; 9],
    style: usize,
    messages: [Vec<(bool, String)>; 9],
    drafts: [String; 9],
}
impl Default for Model {
    fn default() -> Self {
        let mut m = Self {
            page: Stories,
            story: Default::default(),
            work: false,
            tab: Direct,
            room: Some(0),
            detail: false,
            letter: Sealed,
            started: false,
            archived: [false; 9],
            style: 0,
            messages: Default::default(),
            drafts: Default::default(),
        };
        for (id, mine, msg) in [
            (0, false, "周六去看海吗？听说傍晚会有粉色的云。"),
            (0, true, "想去！我把那台老相机也带上。"),
            (0, false, "那就老地方见。你忙完再回，我先去买点吃的。"),
            (1, false, "上次借你的书，读完再还就好。"),
            (2, false, "今天想找点什么乐子？"),
            (
                3,
                false,
                "在广场看到了你的旧相机。我也在拍胶片，周六能一起去吗？",
            ),
            (4, false, "小满：六点在码头集合吧。"),
            (4, false, "陈一：我带了野餐垫，大家带点喝的。"),
            (5, false, "明早开会前一起过一下方案吧。"),
            (6, false, "林可：访谈提纲已经整理好了。"),
            (7, false, "周四的会议改到三点了。"),
        ] {
            m.messages[id].push((mine, msg.into()));
        }
        m
    }
}
fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}
fn button(cmd: &str, title: &str, class: &str) -> String {
    format!("<button type='button' class='{class}' data-act='{cmd}'>{title}</button>")
}
fn avatar(id: usize) -> String {
    format!("<span aria-hidden='true' class='avatar a{id}'></span>")
}
impl Model {
    fn visible(&self, id: usize) -> bool {
        if id >= NAMES.len() || self.work != (5..=7).contains(&id) || (id == OUT && !self.started) {
            return false;
        }
        if id == NOTE && self.letter != Replied {
            return self.tab == Inbox;
        }
        if self.archived[id] {
            return self.tab == Archive;
        }
        if id == 4 || id == 6 {
            self.tab == Groups
        } else {
            self.tab == Direct
        }
    }
    fn sealed(&self, id: usize) -> bool {
        id == NOTE && !matches!(self.letter, Accepted | Replied)
    }
    fn switch(&mut self, tab: Tab, detail: bool) {
        self.page = Chats;
        self.tab = tab;
        self.room = (0..NAMES.len()).find(|&id| self.visible(id));
        self.detail = detail && self.room.is_some();
    }
    fn apply(&mut self, cmd: &str, draft: &str) {
        if let (Chats, Some(id)) = (self.page, self.room) {
            if !self.sealed(id) && self.tab != Archive {
                self.drafts[id] = draft.chars().take(500).collect()
            }
        }
        if self.page == Stories {
            self.scene_action(cmd, draft);
        }
        match cmd {
            "stories" => self.page = Stories,
            "reset" => *self = Self::default(),
            "home" => self.page = Home,
            "plaza" => self.page = Plaza,
            "chat" => {
                self.page = Chats;
                self.detail = false
            }
            "work" | "life" => {
                self.work = cmd == "work";
                self.switch(Direct, false)
            }
            "direct" => self.switch(Direct, false),
            "groups" => self.switch(Groups, false),
            "archive" => self.switch(Archive, false),
            "inbox" if !self.work => self.switch(Inbox, true),
            "write" if !self.work && self.page == Plaza => {
                self.started = true;
                self.switch(if self.archived[OUT] { Archive } else { Direct }, true);
                self.room = Some(OUT);
            }
            "letter" => {
                self.work = false;
                self.switch(
                    if self.letter == Replied {
                        Direct
                    } else {
                        Inbox
                    },
                    true,
                );
                if self.archived[NOTE] {
                    self.switch(Archive, true)
                }
                self.room = Some(NOTE)
            }
            "personal" => {
                self.work = false;
                self.switch(if self.archived[0] { Archive } else { Direct }, true);
                self.room = Some(0)
            }
            "back" => self.detail = false,
            _ if self.page == Chats => {
                if let Some(n) = cmd
                    .strip_prefix("open-")
                    .and_then(|n| n.parse::<usize>().ok())
                {
                    if self.visible(n) {
                        self.room = Some(n);
                        self.detail = true
                    }
                    return;
                }
                let Some(id) = self.room else { return };
                if id == NOTE && self.tab == Inbox {
                    match (cmd, self.letter) {
                        ("accept", Sealed) => self.letter = Accepted,
                        ("ignore", Sealed) => self.letter = Ignored,
                        ("block", Sealed) => self.letter = Blocked,
                        ("restore", Ignored | Blocked) => self.letter = Sealed,
                        _ => {}
                    }
                }
                if self.sealed(id) {
                    return;
                }
                match cmd {
                    "hide" if self.tab == Direct && id != CAT => {
                        self.archived[id] = true;
                        self.switch(Direct, false)
                    }
                    "restore" if self.tab == Archive => {
                        self.archived[id] = false;
                        self.switch(Direct, true);
                        self.room = Some(id)
                    }
                    "lively" | "precise" | "warm" if id == CAT => {
                        self.style = match cmd {
                            "precise" => 1,
                            "warm" => 2,
                            _ => 0,
                        }
                    }
                    "suggest" if id == CAT => {
                        self.messages[id].push((false, REPLIES[self.style].into()))
                    }
                    "send"
                        if self.tab != Archive
                            && (id != OUT || self.messages[id].is_empty())
                            && !self.drafts[id].trim().is_empty() =>
                    {
                        let body = std::mem::take(&mut self.drafts[id]);
                        let mention = body.contains("@橘猫同学");
                        self.messages[id].push((true, body.trim().into()));
                        if id == NOTE && self.letter == Accepted {
                            self.letter = Replied;
                            self.tab = Direct;
                        }
                        if id == CAT || (mention && !self.work && id != OUT) {
                            self.messages[id].push((false, REPLIES[self.style].into()))
                        }
                    }
                    _ => {}
                }
            }
            _ => {}
        }
    }
    fn label(&self) -> &str {
        match self.letter {
            Sealed => "内容已隐藏",
            Ignored => "已忽略",
            Blocked => "已阻止",
            Accepted => "已接收",
            Replied => "已回复",
        }
    }
    fn render(&self) -> String {
        match self.page {
            Stories => self.scenes(),
            Home => String::new(),
            Plaza if self.work => include_str!("../ui/work.html").to_owned(),
            Plaza => include_str!("../ui/plaza.html").replace(
                "{{action}}",
                if self.started {
                    "查看会话"
                } else {
                    "给阿南留言"
                },
            ),
            Chats => {
                let mut s=format!("<div class='shell {}'><aside><div class='side-top'><h2>聊天</h2><div class='toggle'>{}{}</div></div>",if self.detail{"detail"}else{""},
                    button("life","生活",if !self.work{"on"}else{""}),button("work","工作",if self.work{"on"}else{""}));
                let identity = if self.work {
                    "林溪 · 工作号 8016"
                } else {
                    "小溪 · 生活号 0635"
                };
                write!(
                    s,
                    "<div class='identity'>{identity}</div><div class='tabs'>"
                )
                .unwrap();
                for (tab, act, text) in [
                    (Direct, "direct", "个人"),
                    (Groups, "groups", "群聊"),
                    (Archive, "archive", "已收起"),
                ] {
                    s += &button(act, text, if tab == self.tab { "on" } else { "" });
                }
                s += "</div><div class='threads'>";
                if self.room.is_none() {
                    s += "<p class='empty'>这里暂时没有会话。</p>"
                }
                for id in (0..NAMES.len()).filter(|&id| self.visible(id)) {
                    let preview = if self.sealed(id) {
                        self.label().into()
                    } else {
                        self.messages[id]
                            .last()
                            .map_or_else(|| "写第一条留言".to_string(), |m| esc(&m.1))
                    };
                    let title=format!("{}<span class='names'><strong>{}</strong><small>{preview}</small></span><time>{}</time>",avatar(id),NAMES[id],if self.messages[id].last().is_some_and(|m|m.0) {"刚刚"}else{WHEN[id]});
                    s += &button(
                        &format!("open-{id}"),
                        &title,
                        if Some(id) == self.room {
                            "thread selected"
                        } else {
                            "thread"
                        },
                    )
                }
                s += "</div>";
                if !self.work {
                    let label = if self.letter == Sealed {
                        "初次来信　1"
                    } else {
                        "初次来信"
                    };
                    s += &button(
                        "inbox",
                        &format!("<span>{label}</span><span>↗</span>"),
                        if self.tab == Inbox {
                            "inbox on"
                        } else {
                            "inbox"
                        },
                    );
                }
                s += "</aside><section class='conversation'>";
                if let Some(id) = self.room {
                    s += &self.conversation(id)
                } else {
                    s += "<div class='empty big'>这里空空的，正好歇一会儿。</div>"
                }
                s += "</section></div>";
                s
            }
        }
    }
    fn conversation(&self, id: usize) -> String {
        let context = if id == OUT {
            "聊天号 2719"
        } else if id == CAT {
            "预写示例 · 没有连接 AI"
        } else if self.tab == Inbox {
            "初次来信"
        } else if self.tab == Groups {
            "群聊"
        } else {
            "个人"
        };
        let side = if self.work { "工作" } else { "生活" };
        let mut s = format!(
            "<div class='top'>{}{}<div><h3>{}</h3><small>{side} · {context}</small></div>",
            button("back", "‹ 返回", "back"),
            avatar(id),
            NAMES[id]
        );
        if self.tab == Direct && id != CAT {
            s += &button("hide", "收起会话", "sub")
        }
        if self.tab == Archive {
            s += &button("restore", "放回列表", "sub")
        }
        s += "</div>";
        if self.sealed(id) {
            s+="<div class='sealed'><svg viewBox='0 0 64 56' width='68' aria-hidden='true'><rect x='3' y='6' width='56' height='41' rx='10' fill='#fff0f2' stroke='#ffc2cc' stroke-width='2'/><path d='M6 11 31 30 56 11' fill='none' stroke='#e60030' stroke-width='2.5'/><circle cx='48' cy='40' r='14' fill='#e60030' stroke='white' stroke-width='3'/><path d='M45 40v-3a3 3 0 1 1 6 0v3' fill='none' stroke='white' stroke-width='2'/><rect x='43' y='39' width='10' height='7' rx='2' fill='white'/></svg>";
            if self.letter == Sealed {
                s+="<h2>阿哲给你留了一条消息</h2><p>同意接收后才能看到内容。<br>看完可以不回，对方也收不到已读提示。</p>";
                s += &button("accept", "同意接收", "red");
                s += "<div>";
                s += &button("ignore", "忽略", "sub");
                s += &button("block", "阻止", "sub");
                s += "</div>";
            } else {
                write!(
                    s,
                    "<h2>{}</h2><p>内容仍然隐藏，恢复后也需要你同意接收。</p>",
                    self.label()
                )
                .unwrap();
                s += &button(
                    "restore",
                    if self.letter == Blocked {
                        "解除阻止"
                    } else {
                        "移回来信"
                    },
                    "sub",
                );
            }
            s += "</div>";
            return s;
        }
        s += "<div class='log' role='log'>";
        for (mine, body) in &self.messages[id] {
            let who = if *mine { "mine" } else { "" };
            let speaker = if !mine && id != CAT && body_is_example(body) {
                "<small>橘猫同学 · 示例</small>"
            } else {
                ""
            };
            write!(s, "<div class='bubble {who}'>{speaker}{}</div>", esc(body)).unwrap()
        }
        s += "</div>";
        if self.tab == Archive {
            s += "<p class='info'>仅从自己的列表收起。想聊时可以放回来。</p>";
            return s;
        }
        if id == CAT {
            s += "<div class='styles'>";
            for (i, (cmd, name)) in [("lively", "活泼"), ("precise", "严谨"), ("warm", "温柔")]
                .iter()
                .enumerate()
            {
                s += &button(cmd, name, if i == self.style { "on" } else { "" })
            }
            s += &button("suggest", "换个语气试试", "sub");
            s += "</div>";
        }
        if self.tab == Inbox {
            s += "<p class='info'>只有你回复后，对方才能发第二条。</p>"
        }
        if id == OUT {
            if !self.messages[id].is_empty() {
                s += "<p class='info'>这是本地演示。收到回复前，只能留一条。</p>";
                return s;
            }
            s += "<p class='info'>对方同意接收后才能看到内容。收到回复前，只能留一条。</p>";
        }
        let mention = if self.work || id == CAT || id == OUT {
            String::new()
        } else {
            button("mention", "@橘猫同学", "sub")
        };
        write!(s,"<form><textarea maxlength='500' aria-label='写消息' placeholder='{}'>{}</textarea><div class='tools'>{mention}<small>仅本页可见</small><button class='red' type='submit'>{}</button></div></form>",if id==CAT{"试试问「周末有什么好玩的？」"}else{"写点什么…"},esc(&self.drafts[id]),if id==OUT{"发送留言"}else{"发送"}).unwrap();
        s
    }
}
fn body_is_example(body: &str) -> bool {
    REPLIES.contains(&body)
}
#[derive(Default)]
struct View {
    app: Model,
    input: String,
    output: String,
}
thread_local! { static VIEW:RefCell<View>=RefCell::default(); }
#[no_mangle]
pub extern "C" fn input(code: u32) {
    if let Some(c) = char::from_u32(code) {
        VIEW.with(|v| v.borrow_mut().input.push(c))
    }
}
#[no_mangle]
pub extern "C" fn run() -> *const u8 {
    VIEW.with(|v| {
        let mut v = v.borrow_mut();
        let input = std::mem::take(&mut v.input);
        let (cmd, draft) = input.split_once('\n').unwrap_or((&input, ""));
        v.app.apply(cmd, draft);
        v.output = v.app.render();
        v.output.as_ptr()
    })
}
#[no_mangle]
pub extern "C" fn size() -> usize {
    VIEW.with(|v| v.borrow().output.len())
}
#[no_mangle]
pub extern "C" fn page() -> u32 {
    VIEW.with(|v| v.borrow().app.page as u32)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn receiving_is_optional_and_separate_from_reply() {
        let mut m = Model::default();
        for op in [
            "letter", "ignore", "accept", "restore", "block", "accept", "restore", "send",
        ] {
            m.apply(op, "绕过");
            assert!(!m.render().contains("胶片"));
            assert_eq!(m.messages[NOTE].len(), 1);
        }
        m.apply("accept", "");
        assert!(m.render().contains("胶片"));
        assert!(m.tab == Inbox);
        assert_eq!(m.messages[NOTE].len(), 1);
        m.apply("send", "你好");
        assert!(m.tab == Direct);
        assert_eq!(m.letter, Replied);
    }
    #[test]
    fn no_second_note_or_fake_reply() {
        let mut m = Model::default();
        m.apply("plaza", "");
        m.apply("write", "");
        m.apply("send", "@橘猫同学 测试");
        m.apply("send", "第二条");
        assert_eq!(m.messages[OUT].len(), 1);
    }
    #[test]
    fn work_keeps_its_own_feed_and_drafts() {
        let mut m = Model::default();
        m.apply("chat", "");
        m.apply("work", "<b>别发错</b>");
        m.apply("open-0", "");
        assert!(!m.render().contains("别发错"));
        m.apply("plaza", "工作草稿");
        assert!(!m.render().contains("阿南"));
        m.apply("life", "");
        assert!(m.render().contains("&lt;b&gt;别发错"));
        m.apply("work", "");
        assert!(m.render().contains("工作草稿"));
    }
    #[test]
    fn archive_preserves_and_reset_discards() {
        let mut m = Model::default();
        m.apply("chat", "");
        m.apply("send", "晚上见");
        m.apply("hide", "");
        assert!(!m.render().contains("晚上见"));
        m.apply("archive", "");
        assert!(m.render().contains("晚上见"));
        m.apply("restore", "");
        assert!(m.render().contains("晚上见"));
        m.apply("reset", "");
        m.apply("chat", "");
        assert!(!m.render().contains("晚上见"));
    }
}
