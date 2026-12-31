//! The forum is per identity. Posts remain in insertion order; filters never
//! reorder storage, so comments and bookmarks stay with the same entry.
use super::*;
pub(super) const ME: usize = usize::MAX;
pub(super) const TOPICS: [&str; 6] = [
    "日常闲聊",
    "生活求助",
    "兴趣同好",
    "吃喝玩乐",
    "找搭子",
    "其他",
];
#[derive(Default, Clone)]
pub(super) struct Reply {
    pub author: usize,
    pub text: String,
    pub at: u64,
}
#[derive(Default, Clone)]
pub(super) struct Meta {
    pub topics: u8,
    pub question: bool,
    pub saved: bool,
    pub replies: Vec<Reply>,
    pub draft: String,
    pub file: String,
    pub data: String,
}
impl Meta {
    pub fn mask(&self) -> u8 {
        if self.topics == 0 {
            32
        } else {
            self.topics
        }
    }
    pub fn valid(&self) -> bool {
        self.topics <= 63 && self.file.len() <= 400 && valid_file(&self.data)
    }
}
fn valid_file(data: &str) -> bool {
    if data.is_empty() {
        return true;
    }
    let Some((prefix, content)) = data.split_once(',') else {
        return false;
    };
    matches!(
        prefix,
        "data:image/jpeg;base64"
            | "data:image/png;base64"
            | "data:image/webp;base64"
            | "data:application/pdf;base64"
            | "data:text/plain;base64"
    ) && content.len() <= 1_048_576
        && !content.is_empty()
        && content
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"+/=".contains(&b))
}
#[derive(Default)]
pub(super) struct Board {
    pub items: Vec<Meta>,
    pub writing: [Meta; 2],
    pub followed: Vec<usize>,
    pub query: String,
    pub applied: String,
    pub topic: u8,
    pub scope: usize,
    pub author: Option<usize>,
    pub recent_reply: bool,
    pub bios: [String; 2],
}
impl Board {
    pub fn seed(posts: &[Post]) -> Self {
        let items = posts
            .iter()
            .map(|p| {
                let mut m = Meta::default();
                if p.at == 0 {
                    m.topics = match p.author {
                        0 => 1 | 4,
                        3 => 4 | 16,
                        OUT => 8,
                        1 => 2,
                        OTHER => 16,
                        5 => 2 | 4,
                        _ => 1,
                    };
                    m.question = matches!(p.author, 1 | 5 | OUT);
                    for &(author, text) in match p.author {
                        0 => &[
                            (1, "这颜色好温柔。是老码头那边吗？"),
                            (0, "对，沿着栈道往西走五分钟就到了。"),
                        ][..],
                        3 => &[(0, "最后一张一定要留给日落。")][..],
                        OUT => &[(1, "上次我也误打误撞走进了一家特别好的旧书店。")][..],
                        5 => &[(7, "我们只记三件事，结论、谁来做、什么时候再碰头。")][..],
                        _ => &[][..],
                    } {
                        m.replies.push(Reply {
                            author,
                            text: text.into(),
                            at: 0,
                        })
                    }
                }
                m
            })
            .collect();
        Self {
            items,
            bios: [
                "喜欢散步、看海和旧相机。".into(),
                "做事有始有终，聊天有空再回。".into(),
            ],
            ..Self::default()
        }
    }
    pub fn clear_search(&mut self) {
        self.query.clear();
        self.applied.clear();
        self.topic = 0;
        self.scope = 0;
        self.author = None;
        self.recent_reply = false;
    }
}
impl Desk {
    pub(super) fn author_name(&self, id: usize) -> &str {
        if id == ME {
            &self.me().name
        } else {
            &self.rooms[id].name
        }
    }
    pub(super) fn square_entries(&self) -> Vec<usize> {
        let b = &self.board;
        let needle = b.applied.to_lowercase();
        let mut indices: Vec<_> = self
            .posts
            .iter()
            .enumerate()
            .filter(|(i, p)| {
                if p.work != self.work || b.author.is_some_and(|a| a != p.author) {
                    return false;
                }
                let m = &b.items[*i];
                if b.topic != 0 && b.topic & m.mask() == 0 {
                    return false;
                }
                if !match b.scope {
                    1 => b.followed.contains(&p.author),
                    2 => m.saved,
                    3 => p.author == ME,
                    _ => true,
                } {
                    return false;
                }
                let number = if p.author == ME {
                    self.my_number()
                } else {
                    &self.rooms[p.author].number
                };
                needle.is_empty()
                    || p.text.to_lowercase().contains(&needle)
                    || self.author_name(p.author).to_lowercase().contains(&needle)
                    || number.contains(&needle)
                    || TOPICS
                        .iter()
                        .enumerate()
                        .any(|(k, label)| m.mask() & (1 << k) != 0 && label.contains(&needle))
            })
            .map(|(i, _)| i)
            .collect();
        if b.recent_reply {
            indices.sort_by_key(|&i| {
                std::cmp::Reverse(self.board.items[i].replies.last().map(|r| r.at))
            });
        }
        indices
    }
    pub(super) fn square_action(&mut self, cmd: &str) -> bool {
        let idx = |prefix: &str| {
            cmd.strip_prefix(prefix)
                .and_then(|s| s.parse::<usize>().ok())
        };
        let space = self.work as usize;
        let valid = |i: &usize| self.posts.get(*i).is_some_and(|p| p.work == self.work);
        if let Some(i) = idx("topic-").filter(|i| *i <= 6) {
            self.board.topic = if i == 0 { 0 } else { 1 << (i - 1) }
        } else if let Some(i) = idx("tag-").filter(|i| *i < 5 && self.panel == Panel::Compose) {
            self.board.writing[space].topics ^= 1 << i
        } else if let Some(i) = idx("scope-").filter(|i| *i < 4) {
            self.board.scope = i
        } else if let Some(i) = idx("mark-").filter(valid) {
            let m = &mut self.board.items[i];
            m.saved = !m.saved
        } else if let Some(i) = idx("post-menu-").filter(valid) {
            self.panel = Panel::PostMenu(i)
        } else if let Some(i) = idx("discuss-").filter(valid) {
            self.panel = Panel::Discuss(i)
        } else if let Some(i) = idx("author-").filter(valid) {
            self.panel = Panel::Author(self.posts[i].author)
        } else if let Some(i) =
            idx("follow-").filter(|&i| self.rooms.get(i).is_some_and(|r| r.work == self.work))
        {
            if self.board.followed.contains(&i) {
                self.board.followed.retain(|&id| id != i)
            } else {
                self.board.followed.push(i)
            }
        } else {
            match cmd {
                "by-author" => {
                    if let Panel::Author(i) = self.panel {
                        self.board.clear_search();
                        self.board.author = Some(i);
                        self.close();
                    }
                }
                "compose" => self.panel = Panel::Compose,
                "share-post" | "ask-post" if self.panel == Panel::Compose => {
                    self.board.writing[space].question = cmd == "ask-post"
                }
                "remove-file" => {
                    let m = &mut self.board.writing[space];
                    m.file.clear();
                    m.data.clear()
                }
                "discard-post" => {
                    self.board.writing[space] = Meta::default();
                    self.profiles[space].post.clear();
                    self.close()
                }
                "publish" if self.panel == Panel::Compose => {
                    let draft = &mut self.profiles[space].post;
                    if draft.trim().is_empty() {
                        self.feedback = "先写点内容吧。".into();
                        return true;
                    }
                    self.posts.insert(
                        0,
                        Post {
                            work: self.work,
                            author: ME,
                            text: std::mem::take(draft).trim().to_owned(),
                            at: self.now,
                            ..Default::default()
                        },
                    );
                    self.board
                        .items
                        .insert(0, std::mem::take(&mut self.board.writing[space]));
                    self.board.clear_search();
                    self.close();
                    self.feedback = "已发布到本机广场".into();
                }
                "search" => self.board.applied = self.board.query.trim().into(),
                "clear-search" => {
                    self.board.query.clear();
                    self.board.applied.clear()
                }
                "reset-filters" => self.board.clear_search(),
                "recent" | "activity" => self.board.recent_reply = cmd == "activity",
                "interactions" => self.panel = Panel::Interactions,
                "guide" => self.panel = Panel::Guide,
                "reply-post" => {
                    if let Panel::Discuss(i) = self.panel {
                        let m = &mut self.board.items[i];
                        if m.draft.trim().is_empty() {
                            self.feedback = "写一句回复吧。".into()
                        } else {
                            m.replies.push(Reply {
                                author: ME,
                                text: std::mem::take(&mut m.draft).trim().to_owned(),
                                at: self.now,
                            })
                        }
                    }
                }
                "bio" => {
                    self.editing = self.board.bios[space].clone();
                    self.panel = Panel::Bio
                }
                "save-bio" if self.panel == Panel::Bio => {
                    self.board.bios[space] = self.editing.trim().to_owned();
                    self.close()
                }
                _ => return false,
            }
        }
        true
    }
}
#[no_mangle]
pub extern "C" fn attach_file() -> u32 {
    VIEW.with(|v| {
        let mut v = v.borrow_mut();
        let data = std::mem::take(&mut v.input);
        let d = &mut v.app.desk;
        if d.panel != Panel::Compose {
            return 0;
        }
        let Some((file, uri)) = data.split_once('\n') else {
            return 0;
        };
        if file.len() > 400 || !valid_file(uri) {
            return 0;
        }
        let m = &mut d.board.writing[d.work as usize];
        m.file = file.into();
        m.data = uri.into();
        1
    })
}
