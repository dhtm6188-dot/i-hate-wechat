//! One offline inbox, timeline and clock shared by every product surface.
use super::*;
mod assistant;
mod square;
mod store;
use assistant::*;
use square::*;
#[cfg(test)]
mod tests;
mod view;
use std::collections::BTreeMap;

const DAY: u64 = 86400;
const HOUR: u64 = 3600;
const CAT: usize = 2;
const NOTE: usize = 3;
const OUT: usize = 8;
const INVITE: usize = 9;

const OTHER: usize = 13;

const PLAIN: u8 = 0;
const MINE: u8 = 1;
const AI: u8 = 2;
const PHOTO: u8 = 3;
const EVENT: u8 = 4;
const GENERATED: u8 = 5;
#[derive(Default, Clone, PartialEq, Debug)]
pub(super) struct Message {
    kind: u8,
    body: String,
    at: u64,
}
#[derive(Default, Clone)]
struct Pending {
    text: String,
    due: u64,
    quiet: bool,
    scheduled: bool,
}
#[derive(Default, Clone)]
pub(super) struct Room {
    name: String,
    number: String,
    face: usize,
    work: bool,
    people: usize,
    started: bool,
    pub(super) archived: bool,
    expires: u64,
    letter: Option<Letter>,
    outbound: bool,
    invited: bool,
    pub(super) draft: String,
    pub(super) messages: Vec<Message>,
    pending: Option<Pending>,
    muted: bool,
    peek: bool,
    unread: u32,
    quiet_until: u64,
    notice: String,
    acks: u32,
    ack: bool,
    call: u8,
}
impl Room {
    fn group(&self) -> bool {
        self.people > 0
    }
    fn expired(&self, now: u64) -> bool {
        self.expires > 0 && self.expires <= now
    }
    fn sealed(&self) -> bool {
        matches!(self.letter, Some(Sealed | Ignored | Blocked))
    }
    fn request(&self) -> bool {
        self.letter.is_some() && self.letter != Some(Replied)
    }
    fn waiting(&self) -> bool {
        self.outbound && !self.messages.is_empty()
    }
    fn writable(&self, now: u64) -> bool {
        self.started
            && !self.archived
            && !self.invited
            && !self.expired(now)
            && !self.sealed()
            && !self.waiting()
            && self.pending.is_none()
    }
    fn muted_at(&self, t: u64) -> bool {
        self.muted || self.quiet_until > t
    }
    fn tab(&self) -> Tab {
        if self.request() || self.invited {
            Tab::Inbox
        } else if self.archived {
            Tab::Archive
        } else if self.group() {
            Tab::Groups
        } else {
            Tab::Direct
        }
    }
    fn push(&mut self, kind: u8, body: &str, at: u64) {
        self.messages.push(Message {
            kind,
            body: body.to_string(),
            at,
        })
    }
}
#[derive(Clone, Default)]
struct Post {
    work: bool,
    author: usize,
    text: String,
    liked: bool,
    at: u64,
    photo: bool,
}
#[derive(Clone, Default)]
struct Identity {
    name: String,
    face: usize,
    post: String,
}
#[derive(Copy, Clone, PartialEq, Debug, Default)]
enum Tab {
    #[default]
    Direct,
    Groups,
    Archive,
    Inbox,
}
#[derive(Copy, Clone, PartialEq, Debug, Default)]
enum Panel {
    Bio,
    Compose,
    Discuss(usize),
    PostMenu(usize),
    Author(usize),
    Interactions,
    Guide,
    #[default]
    None,
    Card,
    New,
    NewGroup,
    Clock,
    Edit,
    Time,
    Video,
    Help,
}
use Panel::{Card, Clock, Edit, Help, New, NewGroup, Time, Video};
pub(super) struct Desk {
    pub(super) rooms: Vec<Room>,
    profiles: [Identity; 2],
    posts: Vec<Post>,
    board: Board,
    ai: Assistant,
    work: bool,
    tab: Tab,
    room: Option<usize>,
    pub(super) detail: bool,
    panel: Panel,
    style: usize,
    wall: u64,
    offset: u64,
    pub(super) now: u64,
    feedback: String,
    contact_seq: usize,
    temporary_days: u64,
    showcase: bool,
    save: bool,
    face_pick: usize,
    editing: String,
    lookup: String,
    // Stable ordering: updates are appended here, never retarget a pressed row.
    ranks: BTreeMap<usize, u64>,
    seq: u64,
}
impl Default for Desk {
    fn default() -> Self {
        let names = [
            NAMES[0],
            NAMES[1],
            NAMES[2],
            NAMES[3],
            NAMES[4],
            NAMES[5],
            NAMES[6],
            NAMES[7],
            NAMES[8],
            "周末相亲局",
            "春季交流会",
            "周经理",
            "送货师傅",
            "阿简",
        ];
        let numbers = [
            "6028", "7310", "", "8092", "", "1270", "", "9830", "2719", "", "", "4427", "", "2951",
        ];
        let mut rooms: Vec<_> = names
            .iter()
            .enumerate()
            .map(|(i, n)| Room {
                name: n.to_string(),
                number: numbers[i].into(),
                face: i,
                work: matches!(i, 5..=7 | 10 | 11),
                people: match i {
                    4 => 12,
                    6 => 128,
                    9 => 35,
                    10 => 48,
                    _ => 0,
                },
                started: !matches!(i, OUT | 12 | OTHER),
                invited: i == INVITE,
                letter: matches!(i, NOTE | 11).then_some(Sealed),
                outbound: matches!(i, OUT | OTHER),
                call: if i == 1 { 1 } else { 0 },
                ..Default::default()
            })
            .collect();
        for (id, kind, msg) in [
            (0, PLAIN, "周六去看海吗？听说傍晚会有粉色的云。"),
            (0, MINE, "想去！我把那台老相机也带上。"),
            (0, PHOTO, "去年在码头拍的。"),
            (0, PLAIN, "那就老地方见。你忙完再回，我先去买点吃的。"),
            (1, PLAIN, "上次借你的书，读完再还就好。"),
            (2, AI, "想找点乐子吗？选个语气，问问我周末去哪儿。"),
            (
                3,
                PLAIN,
                "在广场看到了你的旧相机。我也在拍胶片，周六能一起去吗？",
            ),
            (4, PLAIN, "小满：六点在码头集合吧。"),
            (4, PLAIN, "陈一：我带了野餐垫，大家带点喝的。"),
            (5, PLAIN, "明早开会前一起过一下方案吧。"),
            (6, PLAIN, "林可：访谈提纲已经整理好了。"),
            (7, PLAIN, "周四的会议改到三点了。"),
            (
                10,
                PLAIN,
                "会议纪要和现场合影都放在这里了，结束后也能回来看。",
            ),
            (11, PLAIN, "明天还是在二楼签到吗？我让同事提前过去摆桌子。"),
        ] {
            rooms[id].push(kind, msg, 0)
        }
        rooms[4].notice = "周六 18:00 · 老码头见，记得带水。".into();
        rooms[4].acks = 8;
        rooms[4].unread = 3;
        rooms[6].notice = "明早九点半，三楼会议室。请带上访谈提纲。".into();
        rooms[6].acks = 83;
        rooms[6].unread = 16;
        rooms[10].notice = "资料保留在归档里，散会后无需退群。".into();
        let mut posts = vec![];
        for (author, text) in [
            (0, "从江边骑车回来，刚好赶上了今天的晚霞。"),
            (3, "翻出一台胶片机，里面居然还剩四张。周末打算拿去拍海。"),
            (OUT, "散步走错两条街，发现了一家手擀面馆。有没有人也喜欢不看地图，随便走走？"),
            (1,"租的房子只有一小块朝北的窗台，想养点不怕阴的植物。大家有什么好养活的推荐吗？"),
            (OTHER,"周日下午想沿着旧铁路走到河边，一小时左右，路上可以拍照。有想一起去的吗？"),
            (5,"大家有没有适合小团队的会议记录方法？我试过轮流记录，散会后总找不到最后定下来的那几件事。"),
            (
                7,
                "三楼的小会议室多了一块白板，画流程图终于不用挤在一张纸上了。",
            ),
        ] {
            posts.push(Post {
                work: matches!(author,5|7),
                author,
                text: text.into(),
                photo: author == 0,
                ..Default::default()
            })
        }
        Self {
            rooms,
            profiles: [
                Identity {
                    name: "小溪".into(),
                    face: 7,
                    post: String::new(),
                },
                Identity {
                    name: "林溪".into(),
                    face: 5,
                    post: String::new(),
                },
            ],
            board: Board::seed(&posts),
            ai: Default::default(),
            posts,
            work: false,
            tab: Tab::Direct,
            room: Some(0),
            detail: false,
            panel: Panel::None,
            style: 0,
            wall: 0,
            offset: 0,
            now: 0,
            feedback: String::new(),
            contact_seq: 0,
            temporary_days: 1,
            showcase: false,
            save: false,
            face_pick: 0,
            editing: String::new(),
            lookup: String::new(),
            ranks: Default::default(),
            seq: 0,
        }
    }
}
fn hm(t: u64) -> String {
    format!("{:02}:{:02}", (t / HOUR) % 24, (t % HOUR) / 60)
}
fn cut(s: &str, n: usize) -> String {
    s.chars().take(n).collect()
}
impl Desk {
    fn me(&self) -> &Identity {
        &self.profiles[self.work as usize]
    }
    fn space(&self) -> &str {
        if self.work {
            "工作"
        } else {
            "生活"
        }
    }
    fn my_number(&self) -> &str {
        if self.work {
            "8016"
        } else {
            "0635"
        }
    }
    fn night(&self) -> bool {
        self.work && !(9..21).contains(&(self.now / HOUR % 24))
    }
    fn morning(&self) -> u64 {
        let t = self.now / DAY * DAY + 9 * HOUR;
        if self.now >= t {
            t + DAY
        } else {
            t
        }
    }
    fn when(&self, t: u64) -> String {
        let date = match (t / DAY) as i64 - (self.now / DAY) as i64 {
            0 => String::new(),
            1 => "明天 ".into(),
            -1 => "昨天 ".into(),
            n if n > 0 => format!("{n} 天后 "),
            n => format!("{} 天前 ", -n),
        };
        format!("{date}{}", hm(t))
    }
    pub(super) fn clock(&mut self, t: u64) -> bool {
        if self.wall == 0 {
            self.rooms[10].expires = t + self.offset + DAY
        }
        self.wall = t;
        self.now = t + self.offset;
        self.rooms.iter().any(|r| {
            r.pending.as_ref().is_some_and(|p| p.due <= self.now)
                || (r.quiet_until != 0 && r.quiet_until <= self.now)
                || (!r.archived && r.expired(self.now))
        })
    }
    fn bump(&mut self, id: usize) {
        self.seq += 1;
        self.ranks.insert(id, self.seq);
    }
    fn visible(&self, id: usize) -> bool {
        self.rooms
            .get(id)
            .is_some_and(|r| r.started && r.work == self.work && r.tab() == self.tab)
    }
    fn list(&self) -> Vec<usize> {
        let mut ids: Vec<_> = (0..self.rooms.len()).filter(|&i| self.visible(i)).collect();
        ids.sort_by_key(|i| std::cmp::Reverse(self.ranks.get(i).copied().unwrap_or(0)));
        ids
    }
    pub(super) fn close(&mut self) {
        self.panel = Panel::None;
        self.feedback.clear()
    }
    fn switch(&mut self, tab: Tab) {
        self.close();
        self.tab = tab;
        self.room = self.list().first().copied();
        self.detail = false;
    }
    fn open(&mut self, id: usize) {
        if id >= self.rooms.len() || !self.rooms[id].started || self.rooms[id].work != self.work {
            return;
        }
        self.close();
        self.tab = self.rooms[id].tab();
        self.room = Some(id);
        self.detail = true;
        self.rooms[id].unread = 0;
    }
    pub(super) fn save_draft(&mut self, page: Page, body: &str) {
        if self.showcase {
            return;
        }
        match self.panel {
            Edit => self.editing = cut(body, 18),
            New | NewGroup => self.lookup = cut(body, 32),
            Panel::Bio => self.editing = cut(body, 80),
            Panel::Compose => self.profiles[self.work as usize].post = cut(body, 2000),
            Panel::Discuss(i) => self.board.items[i].draft = cut(body, 500),
            Panel::None if page == Plaza => self.board.query = cut(body, 60),
            Panel::None if page == Chats => {
                if let Some(id) = self.room {
                    if self.rooms[id].writable(self.now) {
                        self.rooms[id].draft = cut(body, 500)
                    }
                }
            }
            _ => {}
        }
    }
    fn deliver(&mut self, id: usize, p: Pending) {
        let room = &mut self.rooms[id];
        let t = p.due;
        let prompt = assistant::question(id, room, &p.text);
        room.push(MINE, &p.text, t);
        if room.letter == Some(Accepted) {
            room.letter = Some(Replied)
        }
        if p.quiet {
            room.quiet_until = t + HOUR
        }
        let authorized = self.ai.authorized.remove(&id);
        let style = if room.work {
            self.ai.work_style
        } else {
            self.style
        };
        if let Some(prompt) = prompt {
            if prompt.is_empty() {
                room.push(EVENT, "请在 @橘猫AI助手 后面写下问题。", t)
            } else if authorized && self.ai.enabled[room.work as usize] {
                self.ai.enqueue(id, room.work, style, prompt);
            } else {
                room.push(AI, REPLIES[style], t)
            }
        }
        self.bump(id)
    }
    pub(super) fn process(&mut self) {
        let mut ready: Vec<_> = self
            .rooms
            .iter()
            .enumerate()
            .filter_map(|(i, r)| {
                r.pending
                    .as_ref()
                    .filter(|p| p.due <= self.now)
                    .map(|p| (p.due, i))
            })
            .collect();
        ready.sort_unstable();
        for (_, i) in ready {
            let r = &mut self.rooms[i];
            let p = r.pending.take().unwrap();
            if r.expired(p.due) {
                r.draft = p.text
            } else {
                self.deliver(i, p)
            }
        }
        for r in &mut self.rooms {
            if r.quiet_until <= self.now {
                r.quiet_until = 0
            }
            if r.expired(self.now) {
                if let Some(p) = r.pending.take() {
                    r.draft = p.text
                }
                r.archived = true;
                r.call = 0;
            }
        }
        if let Some(i) = self.room {
            if !self.visible(i) {
                if self.rooms[i].work == self.work && self.rooms[i].started {
                    self.tab = self.rooms[i].tab()
                } else {
                    self.switch(self.tab)
                }
            }
        }
    }
    fn queue(&mut self, id: usize, cmd: &str) {
        let night = self.night();
        let scheduled = cmd == "schedule" || (night && cmd != "urgent");
        let due = if scheduled {
            self.morning()
        } else {
            self.now + 5
        };
        let r = &mut self.rooms[id];
        if !r.writable(self.now) || r.draft.trim().is_empty() {
            return;
        }
        if r.expired(due) {
            self.feedback = "送达前会话将到期，请提前发送。".into();
            return;
        }
        self.ai.authorized.remove(&id);
        if self.ai.enabled[self.work as usize] && assistant::question(id, r, &r.draft).is_some() {
            self.ai.authorized.insert(id);
        }
        let text = std::mem::take(&mut r.draft);
        r.pending = Some(Pending {
            text: text.trim().into(),
            due,
            scheduled,
            quiet: cmd == "send-quiet",
        });
        self.close()
    }
    fn advance(&mut self, delta: u64) {
        self.offset = (self.offset + delta).min(DAY * 36500);
        self.now = self.wall + self.offset;
        self.process();
        self.close();
        self.feedback = format!("离线时间已推进至 {}", hm(self.now))
    }
    fn contact(&mut self, id: usize, page: &mut Page) {
        if self
            .rooms
            .get(id)
            .is_some_and(|r| r.work == self.work && !r.group() && (!r.expired(self.now)))
        {
            self.rooms[id].started = true;
            self.open(id);
            *page = Chats;
        }
    }
    fn new_card(&mut self, page: &mut Page) {
        self.contact_seq += 1;
        let number = format!("T{:05}", 6000 + self.contact_seq);
        self.rooms.push(Room {
            name: "送货师傅".to_string(),
            face: 12,
            work: self.work,
            started: true,
            number: number.clone(),
            expires: self.now + 7 * DAY,
            ..Default::default()
        });
        let i = self.rooms.len() - 1;
        self.rooms[i].push(
            EVENT,
            &format!("临时号 {number} · 双方可见 · 7 天有效"),
            self.now,
        );
        self.bump(i);
        self.open(i);
        *page = Chats;
    }
    fn group(&mut self, page: &mut Page) {
        if self.lookup.trim().is_empty() {
            self.feedback = "请先填写群名称。".into();
            return;
        }
        let expires = if self.temporary_days == 0 {
            0
        } else {
            self.now + self.temporary_days * DAY
        };
        let name = self.lookup.trim().to_owned();
        self.rooms.push(Room {
            name,
            face: 4,
            work: self.work,
            started: true,
            people: 3,
            expires,
            notice: "群已建立，欢迎大家。".into(),
            ..Default::default()
        });
        let i = self.rooms.len() - 1;
        self.rooms[i].push(
            EVENT,
            if self.work {
                "林可、周老师已接受邀请 · 示例成员"
            } else {
                "小满、陈一已接受邀请 · 示例成员"
            },
            self.now,
        );
        self.bump(i);
        self.open(i);
        *page = Chats
    }
    pub(super) fn act(&mut self, page: &mut Page, cmd: &str, _text: &str) {
        if cmd == "tick" {
            return;
        }
        self.feedback.clear();
        if cmd == "present" {
            self.showcase = !self.showcase;
            self.close();
            return;
        }
        if self.showcase {
            return;
        }
        if (*page == Plaza || (*page == Me && matches!(cmd, "bio" | "save-bio")))
            && self.square_action(cmd)
        {
            return;
        }
        let index = |prefix: &str| {
            cmd.strip_prefix(prefix)
                .and_then(|s| s.parse::<usize>().ok())
        };
        if let Some(i) = index("peek-") {
            if self.visible(i) {
                self.rooms[i].peek = !self.rooms[i].peek
            }
            return;
        }
        if let Some(i) = index("open-") {
            if self.visible(i) {
                self.open(i);
                *page = Chats
            }
            return;
        }
        if let Some(i) = index("contact-") {
            self.contact(i, page);
            return;
        }
        if let Some(i) = index("like-") {
            if let Some(p) = self
                .posts
                .get_mut(i)
                .filter(|p| p.work == self.work && p.author != usize::MAX)
            {
                p.liked = !p.liked
            }
            return;
        }
        if let Some(i) = index("face-").filter(|&i| i < 9 && i != CAT) {
            self.face_pick = i;
            return;
        }
        match cmd {
            "life" | "work" => {
                self.board.clear_search();
                self.work = cmd == "work";
                if *page == Home || *page == Stories {
                    *page = Chats
                }
                self.switch(Tab::Direct)
            }
            "direct" | "groups" | "archive" | "inbox" => {
                *page = Chats;
                self.switch(match cmd {
                    "groups" => Tab::Groups,
                    "archive" => Tab::Archive,
                    "inbox" => Tab::Inbox,
                    _ => Tab::Direct,
                })
            }
            "personal" | "letter" => {
                self.work = false;
                self.open(if cmd == "letter" { NOTE } else { 0 });
                *page = Chats
            }
            "write" if !self.work => self.contact(OUT, page),
            "plaza" => {
                *page = Plaza;
                self.close()
            }
            "me" => {
                *page = Me;
                self.close()
            }
            "back" => {
                self.detail = false;
                self.close()
            }
            "close" => self.close(),
            "new" => {
                self.lookup.clear();
                self.panel = New
            }
            "find" => {
                let code = self.lookup.trim();
                if let Some(i) = self.rooms.iter().position(|r| {
                    !r.number.is_empty()
                        && r.work == self.work
                        && r.number.eq_ignore_ascii_case(code)
                        && !r.expired(self.now)
                }) {
                    self.contact(i, page)
                } else {
                    self.feedback = "该身份下没有这个示例号码，试试下方联系人。".into()
                }
            }
            "new-group" => {
                self.lookup.clear();
                self.panel = NewGroup
            }
            "day" => self.temporary_days = 1,
            "week" => self.temporary_days = 7,
            "keep" => self.temporary_days = 0,
            "create" => self.group(page),
            "new-card" => self.new_card(page),
            "edit" => {
                self.editing = self.me().name.clone();
                self.face_pick = self.me().face;
                self.panel = Edit
            }
            "apply-profile" => {
                if self.editing.trim().is_empty() {
                    self.feedback = "请填写昵称。".into();
                    return;
                }
                let p = &mut self.profiles[self.work as usize];
                p.name = self.editing.trim().into();
                p.face = self.face_pick;
                self.close()
            }
            "clock" => self.panel = Clock,
            "hour" => self.advance(HOUR),
            "night" => {
                let t = self.now % DAY;
                self.advance(if t < 23 * HOUR {
                    23 * HOUR - t
                } else {
                    DAY + 23 * HOUR - t
                })
            }
            "morning" => self.advance(self.morning() - self.now),
            "tomorrow" => self.advance(DAY),
            "seven" => self.advance(7 * DAY),
            "help" => self.panel = Help,
            "save-local" => self.save = !self.save,
            "inject" => {
                let i = if self.work { 6 } else { 4 };
                self.rooms[i].push(
                    PLAIN,
                    if self.work {
                        "林可：新的会议资料已经发到群里。"
                    } else {
                        "陈一：海边有点凉，记得带件外套。"
                    },
                    self.now,
                );
                self.rooms[i].unread += 1;
                self.bump(i);
                self.close();
                self.feedback = "已添加一条示例群消息。".into()
            }
            "lively" | "precise" | "warm" => {
                self.style = match cmd {
                    "precise" => 1,
                    "warm" => 2,
                    _ => 0,
                }
            }
            _ if *page == Chats => {
                let Some(id) = self.room.filter(|&i| self.visible(i)) else {
                    return;
                };
                self.in_room(id, cmd);
            }
            _ => {}
        }
    }
    fn in_room(&mut self, id: usize, cmd: &str) {
        let r = &mut self.rooms[id];
        if r.invited {
            if cmd == "join" || cmd == "decline" {
                r.invited = false;
                if cmd == "join" {
                    r.people += 1;
                    r.notice = "周日下午三点，图书馆门口见。".into();
                    r.push(EVENT, "你已接受邀请", self.now);
                    self.open(id)
                } else {
                    r.started = false;
                    self.switch(Tab::Inbox);
                    self.feedback = "已忽略，群里不会收到通知。".into()
                }
            }
            return;
        }
        if r.request() {
            match (cmd, r.letter) {
                ("accept", Some(Sealed)) => {
                    r.letter = Some(Accepted);
                    return;
                }
                ("ignore", Some(Sealed)) => {
                    r.letter = Some(Ignored);
                    return;
                }
                ("block", Some(Sealed)) => {
                    r.letter = Some(Blocked);
                    return;
                }
                ("restore", Some(Ignored | Blocked)) => {
                    r.letter = Some(Sealed);
                    return;
                }
                _ => {}
            }
            if r.sealed() {
                return;
            }
        }
        if cmd == "card" {
            self.panel = Card;
            return;
        }
        if r.archived {
            if cmd == "restore" && !r.expired(self.now) {
                r.archived = false;
                self.open(id)
            }
            return;
        }
        match cmd {
            "hide" if !r.request() && r.pending.is_none() => {
                r.archived = true;
                self.switch(self.tab)
            }
            "mute" => {
                self.panel = Panel::None;
                r.muted = !r.muted;
                r.peek = false
            }
            "peek" => {
                self.panel = Panel::None;
                r.peek = !r.peek
            }
            "resume" => r.quiet_until = 0,
            "ack" if !r.notice.is_empty() => r.ack = !r.ack,
            "call" if !r.group() && id != CAT && !r.request() && !r.outbound => self.panel = Video,
            "call-invite" if self.panel == Video && r.call == 0 => {
                r.call = 2;
                self.close()
            }
            "call-accept" if r.call == 1 => {
                r.call = 3;
                self.panel = Video
            }
            "call-text" if r.call == 1 => {
                r.call = 0;
                if r.draft.is_empty() {
                    r.draft = "我现在不方便视频，先打字聊吧。".into()
                }
                self.close()
            }
            "call-end" => {
                r.call = 0;
                self.close()
            }
            "sample-reply" if r.waiting() => {
                r.outbound = false;
                r.push(
                    PLAIN,
                    if id == OUT {
                        "阿南：就在东街路口，蓝色招牌！"
                    } else {
                        "阿简：你好，很高兴收到你的留言。"
                    },
                    self.now,
                );
                self.bump(id)
            }
            "suggest" if id == CAT => r.push(AI, REPLIES[self.style], self.now),
            "send-menu" if r.writable(self.now) => self.panel = Time,
            "send" | "urgent" | "schedule" | "send-quiet" => self.queue(id, cmd),
            "cancel-send" => {
                self.ai.authorized.remove(&id);
                if let Some(p) = r.pending.take() {
                    r.draft = p.text;
                    self.close()
                }
            }
            "deliver-now" => {
                if let Some(mut p) = r.pending.take() {
                    p.due = self.now;
                    self.deliver(id, p);
                    self.process();
                    self.close()
                }
            }
            _ => {}
        }
    }
}
