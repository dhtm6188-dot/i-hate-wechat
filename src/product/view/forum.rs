use super::*;

fn symbol(id: &str) -> String {
    let d = match id {
        "bookmark" => "M6 3h12v18l-6-4-6 4z",
        "search" => "M17 10a7 7 0 1 1-14 0 7 7 0 1 1 14 0M15 15l6 6",
        "note" => "M5 3h10l4 4v14H5zM14 3v6h5M8 12h8M8 16h5",
        "reply" => "M21 11a9 8 0 1 1-17-3A9 8 0 0 1 21 11M6 17l-1 4 6-2",
        "link" => "M11 13l5-5m-1 7 4-4a5 5 0 0 0-7-7L9 7m0 3-5 5a4 4 0 0 0 6 6l4-4",
        _ => "M12 2l2.4 7.6L22 12l-7.6 2.4L12 22l-2.4-7.6L2 12l7.6-2.4z",
    };
    format!("<svg width='18' height='18' aria-hidden='true' viewBox='0 0 24 24' fill='none' stroke='currentColor' stroke-width='1.8' stroke-linecap='round' stroke-linejoin='round'><path d='{d}'/></svg>")
}
fn tags(mask: u8) -> String {
    let mut s = String::new();
    for (i, name) in TOPICS.iter().enumerate() {
        if mask & (1 << i) != 0 {
            s += &format!("<span class='tag t{i}'>{name}</span>")
        }
    }
    s
}
fn attachment(m: &Meta, editing: bool) -> String {
    if m.data.is_empty() {
        return String::new();
    }
    let img = if m.data.starts_with("data:image/") {
        format!("<img src='{}' alt='帖子图片' class='square-photo'>", m.data)
    } else {
        String::new()
    };
    let control = if editing {
        btn("remove-file", "移除")
    } else {
        format!("<a download='{}' href='{}'>下载</a>", esc(&m.file), m.data)
    };
    format!(
        "{img}<div class='file-row'>{}<span>{}</span>{control}</div>",
        symbol("note"),
        esc(&m.file)
    )
}
impl Desk {
    fn author_face(&self, id: usize) -> String {
        avatar(if id == ME {
            self.me().face
        } else {
            self.rooms[id].face
        })
    }
    fn number_for(&self, id: usize) -> String {
        esc(if id == ME {
            self.my_number()
        } else {
            &self.rooms[id].number
        })
    }
    fn person_link(&self, i: usize) -> String {
        let id = self.posts[i].author;
        let cmd = if id == OUT {
            "write".into()
        } else {
            format!("contact-{id}")
        };
        button(
            &cmd,
            if self.rooms[id].started {
                "查看会话"
            } else {
                "私下留言"
            },
            "red",
        )
    }
    fn post_row(&self, i: usize) -> String {
        let p = &self.posts[i];
        let m = &self.board.items[i];
        let author = p.author;
        let mine = author == ME;
        let when = if p.at == 0 {
            "昨天".into()
        } else {
            self.when(p.at)
        };
        let nickname = esc(self.author_name(author));
        let number = self.number_for(author);
        let topics = tags(m.mask());
        let count = m.mask().count_ones();
        let extra = count.saturating_sub(1);
        let kind = if m.question { "提问" } else { "分享" };
        let picture = self.author_face(author);
        let more = icon("more");
        let mut s = format!(
            "<article class='post'>
              <div class='post-head' data-topics='{count}'>
                <button type='button' class='post-person' data-act='author-{i}' aria-label='查看{nickname}的名片'>
                  {picture}
                  <span class='post-meta'>
                    <span class='post-byline'>
                      <b>{nickname}</b><span class='number-chip'>用户号 {number}</span>{topics}
                    </span>
                    <small class='post-stamp'>{when} · {kind}</small>
                  </span>
                </button>
                <button type='button' class='post-more' data-act='post-menu-{i}' aria-label='查看全部话题和帖子操作' aria-haspopup='dialog'>
                  {more}<span>+{extra}</span>
                </button>
              </div>"
        );
        write!(
            s,
            "<button class='post-body' data-act='discuss-{i}'>{}</button>",
            esc(&p.text)
        )
        .unwrap();
        if p.photo {
            s += &scenery()
        }
        s += &attachment(m, false);
        s += "<div class='post-tools'>";
        s += &button(
            &format!("discuss-{i}"),
            &format!(
                "{} 讨论{}",
                symbol("reply"),
                if m.replies.is_empty() {
                    String::new()
                } else {
                    format!(" {}", m.replies.len())
                }
            ),
            "",
        );
        if !mine {
            s += &button(
                &format!("like-{i}"),
                &format!(
                    "{}{}",
                    icon("heart"),
                    if p.liked { "仅作者可见" } else { "喜欢" }
                ),
                if p.liked { "liked" } else { "" },
            );
        }
        s += &button(
            &format!("mark-{i}"),
            &format!(
                "{}{}",
                symbol("bookmark"),
                if m.saved { "已收藏" } else { "收藏" }
            ),
            if m.saved { "bookmarked" } else { "" },
        );
        s += "</div></article>";
        s
    }
    pub(super) fn plaza(&self) -> String {
        let b = &self.board;
        let count = self
            .rooms
            .iter()
            .filter(|r| r.work == self.work && r.started && (r.invited || r.letter == Some(Sealed)))
            .count();
        let mut s=format!("<div class='sheet-page square'><section class='board-wrap'><div class='board-top'><div><h2>聊天广场</h2>{}</div>{}</div><p class='intro'>分享日常，问个问题，找个聊得来的人。</p>",btn("guide","使用须知"),button("compose",if self.me().post.is_empty(){"＋ 发布内容"}else{"继续写草稿"},"new-post"));
        write!(s,"<div class='board-search'>{}<input aria-label='搜索广场' type='search' maxlength='60' placeholder='搜话题、内容、昵称或用户号' value='{}'>{}{}</div>",symbol("search"),esc(&b.query),if b.applied.is_empty(){String::new()}else{tool("clear-search","close","清除搜索")},button("search","搜索","new-post")).unwrap();
        write!(
            s,
            "<div class='board-meta'>{}<div>{}{}</div></div>",
            self.toggle(),
            btn("interactions", "我的互动"),
            btn(
                "inbox",
                &if count == 0 {
                    "初次来信".into()
                } else {
                    format!("初次来信 {count}")
                }
            )
        )
        .unwrap();
        s += "<div class='categories'>";
        s += &button(
            "topic-0",
            "全部",
            if b.topic == 0 {
                "tag all chosen"
            } else {
                "tag all"
            },
        );
        for (k, t) in TOPICS.iter().enumerate() {
            let active = if b.topic == (1 << k) { " chosen" } else { "" };
            s += &button(
                &format!("topic-{}", k + 1),
                &format!("• {t}"),
                &format!("tag t{k}{active}"),
            )
        }
        let items = self.square_entries();
        let filter = b
            .author
            .map(|id| {
                btn(
                    "reset-filters",
                    &format!("只看 {} ×", esc(self.author_name(id))),
                )
            })
            .unwrap_or_default();
        write!(s,"</div><div class='board-count'>{}号广场 · {} 条内容 {filter}</div><div class='paper'><div class='feed-nav'>",self.space(),items.len()).unwrap();
        for (i, name) in ["全部", "关注", "收藏", "我的"].iter().enumerate() {
            s += &button(
                &format!("scope-{i}"),
                name,
                if b.scope == i { "chosen" } else { "" },
            )
        }
        write!(s,"<select aria-label='排序' id='feed-sort'><option value='recent'>最新发布</option><option value='activity' {}>最近回复</option></select></div>",if b.recent_reply{"selected"}else{""}).unwrap();
        if items.is_empty() {
            let help = match b.scope {
                1 => "点作者头像，在名片里关注感兴趣的人。",
                2 => "点帖子下的收藏，想看时再回来。",
                3 => "在这里可以找到自己发布的内容。",
                _ => "试试别的关键词，或换一个话题。",
            };
            write!(
                s,
                "<div class='board-empty'><b>这里暂时没有内容</b><p>{help}</p>{}</div>",
                btn("reset-filters", "查看全部")
            )
            .unwrap();
        } else {
            for i in items {
                s += &self.post_row(i)
            }
            s += "<div class='end'>看到这里就看完了。</div>";
        }
        s += "</div></section></div>";
        s
    }
    pub(super) fn square_panel(&self, panel: Panel) -> String {
        let mut s = String::new();
        let who = self.work as usize;
        let title = match panel {
            Panel::Compose => {
                let m = &self.board.writing[who];
                write!(s,"<div class='idcard'>{}<div><b>{}</b><small>发布到{}广场 · 本机演示</small></div></div>",avatar(self.me().face),esc(&self.me().name),self.space()).unwrap();
                s += &format!(
                    "<div class='post-type'>{}{}</div>",
                    button(
                        "share-post",
                        "分享日常",
                        if !m.question { "on" } else { "" }
                    ),
                    button("ask-post", "问个问题", if m.question { "on" } else { "" })
                );
                s += "<h4>话题 <small>可多选，不选归入其他</small></h4><div class='topic-grid'>";
                for (i, t) in TOPICS[..5].iter().enumerate() {
                    let yes = m.topics & (1 << i) != 0;
                    s += &button(
                        &format!("tag-{i}"),
                        &format!("• {t} <span>{}</span>", if yes { "✓" } else { "＋" }),
                        &format!("tag t{i}{}", if yes { " chosen" } else { "" }),
                    )
                }
                s += "</div><div class='write-area'>";
                s += &entry(
                    "广场正文",
                    &self.me().post,
                    if m.question {
                        "想请大家帮你拿个主意？写下你的问题…"
                    } else {
                        "分享一段近况，或者最近遇到的一件趣事…"
                    },
                    2000,
                );
                s += &format!(
                    "<div>{}<small id='characters'>{} / 2000</small></div></div>",
                    button(
                        "polish",
                        &format!("{} 橘猫AI助手润色", symbol("spark")),
                        "polish"
                    ),
                    self.me().post.chars().count()
                );
                s += &attachment(m, true);
                s+=&format!("<div class='post-footer'><label class='attach'>{} 图片或文件<input id='attachment' type='file' accept='image/jpeg,image/png,image/webp,application/pdf,text/plain'></label>{}{}</div>",symbol("link"),btn("discard-post","清空草稿"),red("publish","发布"));
                s += "<small>可附一份图片、PDF 或 TXT，最大 768 KB。附件只留在本机。</small>";
                "发布内容"
            }
            Panel::Discuss(i) => {
                let m = &self.board.items[i];
                let post = &self.posts[i];
                write!(
                    s,
                    "<div class='discussion'><b>{}</b><p>{}</p>",
                    esc(self.author_name(post.author)),
                    esc(&post.text)
                )
                .unwrap();
                if post.photo {
                    s += &scenery()
                }
                s += &attachment(m, false);
                write!(s, "<h4>讨论 · {}</h4>", m.replies.len()).unwrap();
                for r in &m.replies {
                    write!(
                        s,
                        "<div class='comment'>{}<div><b>{}</b><time>{}</time><p>{}</p></div></div>",
                        self.author_face(r.author),
                        esc(self.author_name(r.author)),
                        if r.at == 0 {
                            "昨天".into()
                        } else {
                            self.when(r.at)
                        },
                        esc(&r.text)
                    )
                    .unwrap()
                }
                if m.replies.is_empty() {
                    s += &hint("还没有回复，来聊两句吧。")
                }
                s += "</div><div class='reply-box'>";
                s += &entry("写回复", &m.draft, "写下你的回复…", 500);
                s += &red("reply-post", "回复");
                s += "</div>";
                "帖子讨论"
            }
            Panel::PostMenu(i) => {
                let author = self.posts[i].author;
                write!(
                    s,
                    "<div class='all-topics'>{}</div>",
                    tags(self.board.items[i].mask())
                )
                .unwrap();
                s += &action(&format!("author-{i}"), "查看名片");
                s += &action(&format!("discuss-{i}"), "进入讨论");
                if author != ME {
                    s += &self.person_link(i);
                }
                "帖子操作"
            }
            Panel::Author(id) => {
                let mine = id == ME;
                let about = if mine {
                    &self.board.bios[who]
                } else {
                    match id {
                        0 => "喜欢在傍晚骑车，偶尔拍一张日落。",
                        1 => "养植物的新手，旧书店的常客。",
                        3 => "胶片摄影 · 城市漫步",
                        OUT => "走街串巷，找家好吃的小店。",
                        OTHER => "喜欢周末散步和认识新朋友。",
                        _ => "一起交流工作方法，分享有用的小经验。",
                    }
                };
                write!(s,"<div class='bio-card'>{}<h2>{}</h2><small>{}号 · 用户号 {}</small><p>{}</p></div>",self.author_face(id),esc(self.author_name(id)),self.space(),self.number_for(id),esc(about)).unwrap();
                if mine {
                    s += &red("bio", "编辑简介");
                    s += &btn("me", "修改昵称与头像")
                } else {
                    s += &red(
                        &format!("contact-{id}"),
                        if self.rooms[id].started {
                            "查看会话"
                        } else {
                            "给对方留言"
                        },
                    );
                    s += &btn(
                        &format!("follow-{id}"),
                        if self.board.followed.contains(&id) {
                            "取消关注"
                        } else {
                            "关注作者"
                        },
                    );
                    s += &hint("关注只整理当前身份的广场，不会通知对方。")
                }
                s += &btn("by-author", "查看发布的帖子 →");
                "聊天名片"
            }
            Panel::Bio => {
                s += &entry("名片简介", &self.editing, "聊聊你最近感兴趣的事", 80);
                s += &red("save-bio", "保存简介");
                "编辑简介"
            }
            Panel::Interactions => {
                let mut found = false;
                for (i, p) in self
                    .posts
                    .iter()
                    .enumerate()
                    .filter(|(_, p)| p.work == self.work)
                {
                    let m = &self.board.items[i];
                    let mut actions = Vec::new();
                    if p.liked {
                        actions.push("喜欢过")
                    }
                    if m.replies.iter().any(|r| r.author == ME) {
                        actions.push("回复过")
                    }
                    if p.author == ME && !m.replies.is_empty() {
                        actions.push("收到回复")
                    }
                    if actions.is_empty() {
                        continue;
                    }
                    found = true;
                    s += &button(
                        &format!("discuss-{i}"),
                        &format!(
                            "<small>{} · {}</small>{}",
                            actions.join("、"),
                            esc(self.author_name(p.author)),
                            esc(&cut(&p.text, 55))
                        ),
                        "interaction",
                    )
                }
                if !found {
                    s += &hint("你喜欢过、回复过的帖子和收到的回复会放在这里。")
                }
                "我的互动"
            }
            Panel::Guide => {
                s+="<div class='guide'><b>只在当前身份的广场里分享</b><p>生活和工作分开。点名字查看名片，想私聊可以先留一句。公开回复和私信是两回事。</p><b>按自己的节奏看</b><p>没有在线名单、热榜或推送。关注和收藏只对自己可见，点赞不公开名单或数量。</p><b>这是一份本机体验</b><p>帖子和互动不会传给其他用户。只有主动启用个人 API 后的提问、测试和润色会访问你填写的接口。不上传附件。</p></div>";
                "广场使用须知"
            }
            _ => return String::new(),
        };
        format!("<div class='shade-panel'><section class='modal-card forum-modal' role='dialog' aria-modal='true' aria-label='{title}'><div class='heading'><h3>{title}</h3>{}</div>{s}</section></div>",tool("close","close","关闭"))
    }
}
