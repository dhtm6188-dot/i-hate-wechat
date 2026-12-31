use super::*;

fn icon(name: &str) -> String {
    let d=match name{
        "chat"=>"M21 11.5a9 8.5 0 1 1-17.2-3.6M3.8 7.9A9 8.5 0 0 1 21 11.5M5 17l-1 4 5-1.5M8 11h.01M12 11h.01M16 11h.01",
        "feed"=>"M21 12a9 9 0 1 1-18 0 9 9 0 1 1 18 0M16.2 7.8l-2.7 5.7-5.7 2.7 2.7-5.7z",
        "user"=>"M16 8a4 4 0 1 1-8 0 4 4 0 1 1 8 0M4 21v-1a8 5 0 0 1 16 0v1",
        "clock"=>"M21 12a9 9 0 1 1-18 0 9 9 0 1 1 18 0M12 6v6l4 2",
        "shield"=>"M12 2 4 5v6q0 7 8 11 8-4 8-11V5zM9 12l2 2 4-5",
        "new"=>"M12 5v14M5 12h14",
        "cam"=>"M14 9l7-4v14l-7-4M5 5h6a3 3 0 0 1 3 3v8a3 3 0 0 1-3 3H5a3 3 0 0 1-3-3V8a3 3 0 0 1 3-3",
        "mail"=>"M5 4h14a3 3 0 0 1 3 3v10a3 3 0 0 1-3 3H5a3 3 0 0 1-3-3V7a3 3 0 0 1 3-3M3 6l9 7 9-7",
        "more"=>"M4 12h.5M12 12h.5M20 12h.5",
        "heart"=>"M12 21 3.8 13A5.7 5.7 0 0 1 12 5a5.7 5.7 0 0 1 8.2 8Z",
        "arrow"=>"M19 12H5m6-6-6 6 6 6",
        "folder"=>"M2 8V5h8l2 3h10v12H2zM2 10h20",
        "quiet"=>"M3 3l18 18M7 7q-1 1-1 6l-2 4h13m-7 3q2 2 4 0M10 4q8-2 8 8",
        "help"=>"M21 12a9 9 0 1 1-18 0 9 9 0 1 1 18 0M9 9a3 3 0 1 1 5 2l-2 2v1m0 3v.2",
        _=>"M6 6l12 12M18 6 6 18"
    };
    format!("<svg width='20' height='20' aria-hidden='true' viewBox='0 0 24 24' fill='none' stroke='currentColor' stroke-width='1.8' stroke-linecap='round' stroke-linejoin='round'><path d='{d}'/></svg>")
}
fn tool(cmd: &str, id: &str, label: &str) -> String {
    format!("<button type='button' class='tool' data-act='{cmd}' aria-label='{label}' title='{label}'>{}</button>",icon(id))
}
fn btn(cmd: &str, label: &str) -> String {
    button(cmd, label, "plain")
}
fn red(cmd: &str, label: &str) -> String {
    button(cmd, label, "red")
}
fn action(cmd: &str, label: &str) -> String {
    button(cmd, &format!("{label}<span>›</span>"), "setting")
}
fn hint(text: &str) -> String {
    format!("<p class='hint'>{text}</p>")
}
fn entry(label: &str, text: &str, placeholder: &str, max: usize) -> String {
    format!("<textarea data-entry rows='2' maxlength='{max}' aria-label='{label}' placeholder='{placeholder}'>{}</textarea>",esc(text))
}
fn face(r: &Room) -> String {
    if r.group() {
        format!(
            "<span class='mosaic'>{}{}{}{}</span>",
            avatar(r.face),
            avatar(1),
            avatar(3),
            avatar(0)
        )
    } else {
        avatar(r.face)
    }
}
fn name(r: &Room) -> String {
    esc(&r.name)
}
fn scenery() -> String {
    format!(
        "<div class='memory'>{}</div>",
        include_str!("../../ui/lake.svg").trim()
    )
}
fn link_profile(r: &Room) -> String {
    format!(
        "<div class='idcard'>{}<div><b>{}</b><small>{}</small></div></div>",
        face(r),
        name(r),
        if r.group() {
            format!("群聊 · {} 人", r.people)
        } else if r.number.is_empty() {
            "本地示例".into()
        } else {
            format!("聊天号　{}", esc(&r.number))
        }
    )
}
impl Desk {
    pub(crate) fn render(&self, page: Page) -> String {
        if self.showcase {
            return format!("<section class='veil'><div>{}<h2>演示模式已开启</h2><p>本页的头像、会话、通知和动态都已隐藏。<br>其他应用的通知仍由系统管理。</p>{}</div></section>",icon("shield"),red("present","结束演示，恢复显示"));
        }
        let mut s = String::from("<section class='desk'>");
        s+=&format!("<div class='appbar'><button class='brand' data-act='stories' aria-label='返回 20 个瞬间'><i></i>I&nbsp;<em>Hate</em>&nbsp;WeChat</button><div class='desk-nav' role='navigation'>");
        for (key, label, id, on) in [
            ("chat", "聊天", "chat", page == Chats),
            ("plaza", "广场", "feed", page == Plaza),
            ("me", "我的", "user", page == Me),
        ] {
            s += &button(
                key,
                &format!("{}{label}", icon(id)),
                if on { "active" } else { "" },
            )
        }
        s += "</div><div class='utility'>";
        s += &button(
            "clock",
            &format!("{}<span>离线</span> {}", icon("clock"), hm(self.now)),
            "clock",
        );
        s += &tool("present", "shield", "演示模式");
        s += &tool("help", "help", "使用指引");
        s += "</div></div>";
        if page == Chats {
            s += &self.chats()
        }
        if page == Plaza {
            s += &self.plaza()
        }
        if page == Me {
            s += &self.settings()
        }
        if self.panel != Panel::None {
            s += &self.panel_html()
        }
        if !self.feedback.is_empty() {
            s += &format!(
                "<div class='flash' role='status'>{}</div>",
                esc(&self.feedback)
            )
        }
        s += "</section>";
        s
    }
    fn toggle(&self) -> String {
        format!(
            "<div class='toggle'>{}{}</div>",
            button("life", "生活", if !self.work { "on" } else { "" }),
            button("work", "工作", if self.work { "on" } else { "" })
        )
    }
    fn chats(&self) -> String {
        let mut s=format!("<div class='shell {}'><aside><div class='account'><button data-act='me'>{}<span><b>{}</b><small>{}号 · {}</small></span></button>{}</div><div class='side-top'><h2>聊天</h2>{}</div><div class='tabs'>",if self.detail{"detail"}else{""},avatar(self.me().face),esc(&self.me().name),self.space(),self.my_number(),self.toggle(),tool("new","new","新建会话"));
        for (tab, cmd, label) in [
            (Tab::Direct, "direct", "个人"),
            (Tab::Groups, "groups", "群聊"),
            (Tab::Archive, "archive", "已收起"),
        ] {
            s += &button(cmd, label, if tab == self.tab { "on" } else { "" })
        }
        s += "</div><div class='threads'>";
        if self.tab == Tab::Inbox {
            s += "<p class='box-title'>初次来信与群邀请</p>"
        }
        if self.room.is_none() {
            s += &hint(if self.tab == Tab::Archive {
                "收起的会话和到期的群会放在这里。"
            } else {
                "暂时没有新来信。"
            })
        }
        for i in self.list() {
            let r = &self.rooms[i];
            let pending = r.pending.as_ref();
            let silent = r.muted_at(self.now);
            let sub = if r.sealed() {
                match r.letter {
                    Some(Ignored) => "来信已忽略",
                    Some(Blocked) => "已阻止",
                    _ => "留言内容已隐藏",
                }
                .to_string()
            } else if r.invited {
                "群邀请 · 尚未加入".into()
            } else if r.expired(self.now) {
                "已到期 · 仅供查看".into()
            } else if let Some(p) = pending {
                if p.scheduled {
                    format!("预约 {}", self.when(p.due))
                } else {
                    "等待送出".into()
                }
            } else if !r.draft.is_empty() {
                format!("<em>草稿</em> {}", esc(&r.draft))
            } else if r.call == 1 {
                "视频邀请 · 静默".into()
            } else if silent && !r.peek {
                "消息免打扰".into()
            } else {
                r.messages
                    .last()
                    .map_or("写第一条留言".into(), |m| esc(&m.body))
            };
            let stamp = if r.sealed() || r.invited {
                "".to_string()
            } else {
                r.messages.last().map_or_else(String::new, |m| {
                    if m.at > 0 {
                        self.when(m.at)
                    } else {
                        match i {
                            0 | 4 | 5 | 6 => "刚才",
                            2 => "周一",
                            _ => "昨天",
                        }
                        .to_string()
                    }
                })
            };
            let mark = if r.unread > 0 && (!silent || r.peek) {
                format!("<b class='badge'>{}</b>", r.unread)
            } else if silent {
                icon("quiet")
            } else {
                String::new()
            };
            let title=format!("{}<span class='names'><strong>{}</strong><small>{sub}</small></span><span class='stamp'>{stamp}{mark}</span>",face(r),name(r));
            s += &button(
                &format!("open-{i}"),
                &title,
                if Some(i) == self.room {
                    "thread selected"
                } else {
                    "thread"
                },
            );
        }
        s += "</div>";
        if self.tab == Tab::Groups {
            if let Some((i, r)) = self.rooms.iter().enumerate().find(|(_, r)| {
                r.work == self.work && r.group() && r.muted_at(self.now) && !r.archived
            }) {
                s += &button(
                    &format!("peek-{i}"),
                    if r.peek {
                        "隐藏静音群未读数"
                    } else {
                        "查看静音群未读数"
                    },
                    "plain muted-peek",
                )
            }
        }
        let count = self
            .rooms
            .iter()
            .filter(|r| r.work == self.work && r.started && (r.letter == Some(Sealed) || r.invited))
            .count();
        s += &button(
            "inbox",
            &format!(
                "{}初次来信与群邀请 <span>{}</span>",
                icon("mail"),
                if count == 0 {
                    String::new()
                } else {
                    count.to_string()
                }
            ),
            if self.tab == Tab::Inbox {
                "inbox on"
            } else {
                "inbox"
            },
        );
        s += "</aside><section class='conversation'>";
        if let Some(i) = self.room {
            s += &self.conversation(i)
        } else {
            s += "<div class='empty big'><div class='holiday-mini'></div>这里暂时没有会话。</div>"
        }
        s += "</section></div>";
        s
    }
    fn conversation(&self, i: usize) -> String {
        let r = &self.rooms[i];
        let context = if i == CAT {
            "预写示例 · 未连接 AI".to_string()
        } else if r.invited {
            "私人邀请".into()
        } else if r.request() {
            "初次来信".into()
        } else if r.group() {
            format!("群聊 · {} 人", r.people)
        } else if r.expires > 0 {
            "临时联系".into()
        } else {
            "个人聊天".into()
        };
        let mut s=format!("<div class='top'>{}{}<button class='title-btn' data-act='card'><b>{}</b><small>{} · {context}</small></button><div class='row-tools'>",button("back",&icon("arrow"),"back"),face(r),name(r),self.space());
        if !r.invited && !r.sealed() {
            if !r.group() && i != CAT && !r.request() && !r.outbound && !r.archived {
                s += &tool("call", "cam", "静默视频邀请")
            }
            if !r.archived && !r.request() && r.pending.is_none() {
                s += &tool("hide", "folder", "收起会话")
            }
            s += &tool("card", "more", "会话详情");
        }
        s += "</div></div>";
        if r.invited {
            s+=&format!("<div class='sealed'>{}<h2>陈一邀请你加入{}</h2><p>周日下午见面 · 已有 {} 人<br>加入前不会出现在成员列表里。</p>{}{}</div>",face(r),name(r),r.people,red("join","加入群聊"),btn("decline","忽略邀请"));
            return s;
        }
        if r.sealed() {
            let title = match r.letter {
                Some(Ignored) => "已忽略来信".into(),
                Some(Blocked) => "已阻止联系".into(),
                _ => format!("{} 给你留了一条消息", name(r)),
            };
            s+=&format!("<div class='sealed'>{}<h2>{title}</h2><p>同意接收后才能看到正文。<br>看完不必回复，对方收不到已读提示。</p>",icon("mail"));
            if r.letter == Some(Sealed) {
                s += &red("accept", "同意接收");
                s += &format!(
                    "<div>{}{}</div>",
                    btn("ignore", "忽略"),
                    btn("block", "阻止")
                )
            } else {
                s += &btn(
                    "restore",
                    if r.letter == Some(Ignored) {
                        "移回来信"
                    } else {
                        "解除阻止"
                    },
                )
            }
            return s + "</div>";
        }
        if r.expires > 0 {
            s += &hint(&if r.expired(self.now) {
                "已到期 · 历史记录仍可查看".into()
            } else {
                format!(
                    "{} 到期 · {}",
                    self.when(r.expires),
                    if r.group() {
                        "自动归档".into()
                    } else {
                        format!("临时号 {}", esc(&r.number))
                    }
                )
            })
        }
        if !r.archived && r.muted_at(self.now) {
            s += &format!(
                "<div class='ribbon'>{}{} {}</div>",
                icon("quiet"),
                if r.muted {
                    "已静音".into()
                } else {
                    format!("静音至 {}", self.when(r.quiet_until))
                },
                if r.muted {
                    btn("mute", "取消静音")
                } else {
                    btn("resume", "恢复提醒")
                }
            )
        }
        if !r.archived && r.call != 0 {
            let actions = match r.call {
                1 => red("call-accept", "接受") + &btn("call-text", "文字聊"),
                3 => btn("call-end", "结束演示"),
                _ => btn("call-end", "取消邀请"),
            };
            let label = match r.call {
                1 => "邀请你视频聊天",
                3 => "模拟通话中 · 未用相机",
                _ => "已发静默邀请",
            };
            s += &format!("<div class='ribbon'>{}{label} {actions}</div>", icon("cam"))
        }
        if !r.notice.is_empty() {
            let ack = if !r.archived {
                btn(
                    "ack",
                    if r.ack {
                        "撤销确认"
                    } else {
                        "我收到了"
                    },
                )
            } else {
                String::new()
            };
            s+=&format!("<div class='notice'><div><em>群公告</em> {}<small>已确认 {} 人</small></div>{ack}</div>",esc(&r.notice),r.acks+u32::from(r.ack))
        }
        s += "<div class='log' role='log'>";
        if r.outbound && r.messages.is_empty() {
            s += &hint("对方同意接收后才能看到正文。收到回复前只能留一条。")
        }
        if !r.messages.is_empty() {
            s += "<div class='date-mark'>离线对话</div>"
        }
        for m in &r.messages {
            let body = esc(&m.body);
            if m.kind == EVENT {
                s += &hint(&body);
                continue;
            }
            let mine = m.kind == MINE;
            let face = if mine {
                self.me().face
            } else if m.kind == AI {
                CAT
            } else if r.group() {
                if m.body.starts_with("陈一") {
                    1
                } else if r.work {
                    7
                } else {
                    0
                }
            } else {
                r.face
            };
            let stamp = if m.at > 0 {
                self.when(m.at)
            } else {
                String::new()
            };
            let speaker = if m.kind == AI {
                "<small>橘猫同学 · 本地示例</small>"
            } else {
                ""
            };
            let photo = if m.kind == PHOTO {
                scenery()
            } else {
                String::new()
            };
            write!(s,"<div class='talk {}'>{}<div class='talk-content'><div class='bubble {}'>{speaker}{photo}{body}</div><time>{stamp}</time></div></div>",if mine{"own"}else{""},avatar(face),if mine{"mine"}else{""}).unwrap()
        }
        s += "</div>";
        if r.archived {
            if !r.expired(self.now) {
                s += &actions("仅从自己的列表收起。", &btn("restore", "放回列表"))
            }
            return s;
        }
        if let Some(p) = &r.pending {
            let status = if p.scheduled {
                format!("已预约 {} · 尚未送出", self.when(p.due))
            } else {
                format!("<span data-until='{}'>等待送出</span>", p.due)
            };
            s += &format!(
                "<div class='holding'><small>{status}</small><p>{}</p><div>{}{}</div></div>",
                esc(&p.text),
                btn(
                    "cancel-send",
                    if p.scheduled {
                        "取消预约"
                    } else {
                        "撤回草稿"
                    }
                ),
                red("deliver-now", "立即发送")
            );
            return s;
        }
        if r.waiting() {
            return s + &actions(
                "收到回复后，才能继续发送。",
                &btn("sample-reply", "载入示例回信"),
            );
        }
        if i == CAT {
            s += "<div class='styles'>";
            for (n, (cmd, v)) in [("lively", "活泼"), ("precise", "严谨"), ("warm", "温柔")]
                .iter()
                .enumerate()
            {
                s += &button(cmd, v, if n == self.style { "on" } else { "" })
            }
            s += &btn("suggest", "看看示例");
            s += "</div>"
        }
        if r.request() {
            s += &hint("你回复后，对方才能继续发。")
        }
        let placeholder = if r.outbound {
            "想说什么事？可以直接告诉对方…".into()
        } else if r.group() {
            format!("发给 {} · {} 人", name(r), r.people)
        } else {
            "写点什么…".into()
        };
        let mention = if !self.work && i != CAT && !r.outbound {
            btn("mention", "@橘猫同学")
        } else {
            String::new()
        };
        let receiver = if r.group() {
            format!("{} · {} 人", name(r), r.people)
        } else if self.night() {
            "工作时间外".into()
        } else {
            "".into()
        };
        let send = if self.night() {
            "预约 09:00"
        } else if r.outbound {
            "发送留言"
        } else {
            "发送"
        };
        write!(s,"<form>{}<div class='tools'>{mention}<small>{receiver}</small>{}<button class='red' type='submit'>{send}</button></div></form>",entry("写消息",&r.draft,&placeholder,500),tool("send-menu","clock","发送选项")).unwrap();
        s
    }
    fn plaza(&self) -> String {
        let mut s=format!("<div class='sheet-page'><div class='heading'><h2>广场</h2>{}</div><p class='intro'>只看{}号 · 按发布时间排列</p><div class='compose-post'>{}{}<div><small>发布到{}广场</small>{}</div></div>",self.toggle(),self.space(),avatar(self.me().face),entry("分享动态",&self.me().post,"今天有什么想分享的？",500),self.space(),red("publish","发布"));
        for (n, p) in self
            .posts
            .iter()
            .enumerate()
            .filter(|(_, p)| p.work == self.work)
        {
            let mine = p.author == usize::MAX;
            let (av, nick) = if mine {
                (self.me().face, esc(&self.me().name))
            } else {
                (self.rooms[p.author].face, name(&self.rooms[p.author]))
            };
            let time = if p.at == 0 {
                "昨天".into()
            } else {
                self.when(p.at)
            };
            write!(
                s,
                "<article>{}<div><b>{nick}</b><time>{time}</time><p>{}</p>{}",
                avatar(av),
                esc(&p.text),
                if p.photo { scenery() } else { String::new() }
            )
            .unwrap();
            if !mine {
                let id = p.author;
                let key = if id == OUT {
                    "write".into()
                } else {
                    format!("contact-{id}")
                };
                let dest = if self.rooms[id].started {
                    "查看会话".into()
                } else {
                    format!("给{nick}留言")
                };
                let liked = if p.liked {
                    "已喜欢 · 仅作者可见"
                } else {
                    "喜欢"
                };
                write!(
                    s,
                    "<div class='post-links'>{}{}</div>",
                    button(
                        &format!("like-{n}"),
                        &format!("{}{liked}", icon("heart")),
                        if p.liked { "liked" } else { "" }
                    ),
                    btn(&key, &dest)
                )
                .unwrap()
            }
            s += "</div></article>"
        }
        s += "<div class='end'>今天就到这里。</div></div>";
        s
    }
    fn settings(&self) -> String {
        let mut s=format!("<div class='sheet-page'><div class='heading'><h2>我的</h2>{}</div><div class='profile-box'>{}<div><h2>{}</h2><small>{}号 · {}</small></div>{}</div>",self.toggle(),avatar(self.me().face),esc(&self.me().name),self.space(),self.my_number(),btn("edit","修改资料"));
        s += "<div class='options'>";
        s += &action("new-card", "生成送货用的七天临时号");
        s += &action("clock", "离线时钟与示例消息");
        s += &action("present", "开启演示模式");
        s += &action("help", "完整产品使用指引");
        s += "</div><div class='options'>";
        s += &action(
            "save-local",
            if self.save {
                "关闭本机保存并清除存档"
            } else {
                "开启本机保存"
            },
        );
        s += &hint(if self.save {
            "只保存在此浏览器。关闭后清除存档，本次体验仍可继续。"
        } else {
            "默认刷新即重置。开启后会在本机明文保存两种身份的对话、草稿和设置。请只输入虚构内容。"
        });
        s += &action("reset", "清空并重置体验");
        s += &action("stories", "返回 20 个对比场景");
        s += "</div></div>";
        s
    }
    fn panel_html(&self) -> String {
        let mut body = String::new();
        let title = match self.panel {
            New => {
                body += &hint("用聊天号直接联系，无需加好友。仅支持当前身份下的示例号码。");
                body += &entry(
                    "聊天号",
                    &self.lookup,
                    if self.work {
                        "试试 1270"
                    } else {
                        "试试 2951 或 2719"
                    },
                    32,
                );
                body += &red("find", "按号码联系");
                body += "<div class='options'>";
                body += &action("new-group", "新建群聊");
                body += &action("new-card", "生成七天临时号");
                body += "</div><h4>示例联系人</h4>";
                for (i, r) in self.rooms.iter().enumerate().filter(|(_, r)| {
                    r.work == self.work
                        && !r.number.is_empty()
                        && !r.request()
                        && !r.expired(self.now)
                }) {
                    body += &button(&format!("contact-{i}"), &link_profile(r), "contact-option");
                }
                "开始聊天"
            }
            NewGroup => {
                body += &entry("群名称", &self.lookup, "给群聊起个名字", 32);
                body += &hint(if self.work {
                    "离线示例成员 · 周老师、林可"
                } else {
                    "离线示例成员 · 小满、陈一"
                });
                body += "<h4>自动归档</h4><div class='styles'>";
                for (day, key, label) in [
                    (1, "day", "一天后"),
                    (7, "week", "七天后"),
                    (0, "keep", "长期群"),
                ] {
                    body += &button(
                        key,
                        label,
                        if day == self.temporary_days { "on" } else { "" },
                    )
                }
                body += "</div>";
                body += &red("create", "建立群聊");
                "新建群聊"
            }
            Edit => {
                body += &entry("昵称", &self.editing, "昵称", 18);
                body += &format!(
                    "<h4>只修改{}号头像</h4><div class='face-grid'>",
                    self.space()
                );
                for i in [0, 1, 3, 5, 7, 8] {
                    body += &format!(
                        "<button aria-label='头像 {i}' class='{}' data-act='face-{i}'>{}</button>",
                        if self.face_pick == i { "picked" } else { "" },
                        avatar(i)
                    )
                }
                body += "</div>";
                body += &red("apply-profile", "保存资料");
                "修改资料"
            }
            Clock => {
                body += &format!("<div class='timeface'>{}</div>", hm(self.now));
                body += &hint("只快进本页时间。预约、静音和到期都会一起生效，设备时钟不受影响。");
                body += "<div class='options'>";
                for (cmd, title) in [
                    ("night", "到下一次 23:00"),
                    ("morning", "到下一次 09:00"),
                    ("hour", "向前一小时"),
                    ("tomorrow", "向前一天"),
                    ("seven", "向前七天"),
                    ("inject", "收到一条示例群消息"),
                ] {
                    body += &action(cmd, title)
                }
                body += "</div>";
                "离线时钟"
            }
            Card => {
                if let Some(i) = self.room {
                    let r = &self.rooms[i];
                    body += &link_profile(r);
                    if r.group() {
                        body += &hint(if r.expires == 0 {
                            "长期群聊"
                        } else {
                            "临时群到期后自动归档，仍可查看记录。"
                        })
                    }
                    if !r.invited && !r.sealed() && !r.archived {
                        body += &action(
                            "mute",
                            if r.muted {
                                "关闭免打扰"
                            } else {
                                "开启免打扰，隐藏未读数"
                            },
                        );
                        if r.muted_at(self.now) {
                            body += &action(
                                "peek",
                                if r.peek {
                                    "隐藏未读数"
                                } else {
                                    "显示未读数"
                                },
                            )
                        }
                        if !r.request() && r.pending.is_none() {
                            body += &action("hide", "收起会话")
                        }
                        body += &red("close", "回到对话");
                    } else if r.archived && !r.expired(self.now) {
                        body += &red("restore", "放回会话列表")
                    }
                }
                "聊天名片"
            }
            Time => {
                body += &hint("普通消息有五秒撤销时间。预约消息可在送出前取消。");
                if let Some(i) = self.room {
                    if self.rooms[i].draft.trim().is_empty() {
                        body += &hint("写好消息后，可以选择预约、立即发送，或回复后静音一小时。")
                    } else {
                        body += &action("urgent", "现在发送 · 五秒内可撤销");
                        body += &action(
                            "schedule",
                            &format!("预约 {} 送出", self.when(self.morning())),
                        );
                        body += &action(
                            "send-quiet",
                            if self.night() {
                                "预约送出，送出后静音一小时"
                            } else {
                                "回复并静音一小时"
                            },
                        );
                    }
                }
                "发送选项"
            }
            Video => {
                if let Some(i) = self.room {
                    let r = &self.rooms[i];
                    body += &link_profile(r);
                    body += &hint("只演示邀请流程，不启用相机或麦克风。");
                    match r.call {
                        0 => body += &red("call-invite", "发送静默视频邀请"),
                        1 => {
                            body += &red("call-accept", "接受邀请");
                            body += &btn("call-text", "先用文字聊")
                        }
                        2 => body += &btn("call-end", "取消邀请"),
                        _ => {
                            body += &hint("已接受 · 模拟通话中");
                            body += &red("call-end", "结束通话")
                        }
                    }
                }
                "视频邀请"
            }
            Help => {
                body+="<div class='guide'><b>用一段对话试试</b><p>给小满发消息，五秒内撤回。点输入框旁的时钟，可以回复后静音。陈一还有一条视频邀请。</p><b>再换个身份</b><p>在生活和工作之间切换，看看各自的草稿、初次来信、群聊和广场。用生活号点「＋」输入 2951，试试只留一句话。</p><b>把时间调到深夜</b><p>点右上时钟，快进到 23:00。工作号默认预约到早上。试试到期的临时群和七天号码。</p><b>想要一点安静</b><p>点聊天标题设置免打扰。点盾牌暂时遮住整个应用。所有互动只在本页模拟，不联网。</p></div>";
                body += &action("stories", "回看 20 个对比场景");
                "使用指引"
            }
            Panel::None => return String::new(),
        };
        format!("<div class='shade-panel'><section class='modal-card' role='dialog' aria-modal='true' aria-label='{title}'><div class='heading'><h3>{title}</h3>{}</div>{body}</section></div>",tool("close","close","关闭"))
    }
}
fn actions(text: &str, action: &str) -> String {
    format!("<div class='ribbon'>{text} {action}</div>")
}
