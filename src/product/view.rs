use super::*;
mod forum;
mod group;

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
fn media_card(name: &str, key: &str, remove: &str) -> String {
    if key.is_empty() {
        return String::new();
    }
    if media::descriptor(key).is_none() {
        return hint("旧版附件尚未转换，原存档仍保留。");
    }
    let remove = if remove.is_empty() {
        String::new()
    } else {
        btn(remove, "移除")
    };
    format!("<div class='media-card' data-media='{}' data-file='{}'><div class='media-body'></div><div class='media-actions'><strong>{}</strong>{remove}</div></div>",esc(key),esc(name),esc(name))
}
fn scenery() -> String {
    format!(
        "<div class='memory'>{}</div>",
        include_str!("../../ui/lake.svg").trim()
    )
}
fn link_profile(r: &Room, picture: String) -> String {
    format!(
        "<div class='idcard'>{}<div><b>{}</b><small>{}</small></div></div>",
        picture,
        name(r),
        if r.group() {
            format!("群号 {} · {} 人", r.number, r.people)
        } else if r.number.is_empty() {
            "本地示例".into()
        } else {
            format!(
                "{} {}",
                if r.expires > 0 {
                    "临时号"
                } else {
                    "用户号"
                },
                esc(&r.number)
            )
        }
    )
}
impl Desk {
    pub(crate) fn render(&self, page: Page) -> String {
        if self.showcase {
            return format!("<section class='veil'><div>{}<h2>演示模式已开启</h2><p>本页的头像、会话、通知和动态都已隐藏。<br>其他应用的通知仍由系统管理。</p>{}</div></section>",icon("shield"),red("present","结束演示，恢复显示"));
        }
        let mut s = String::from("<section class='desk'>");
        s+=&format!("<div class='appbar'><button class='brand' data-act='stories' aria-label='返回 22 个瞬间'><i></i>I&nbsp;<em>Hate</em>&nbsp;WeChat</button><div class='desk-nav' role='navigation'>");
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
            &format!("{}<span>本地</span> {}", icon("clock"), hm(self.now)),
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
        let mut s=format!("<div class='shell {}'><aside><div class='account'><button data-act='me'>{}<span><b>{}</b><small>{}号 · {}</small></span></button>{}</div><div class='side-top'><h2>聊天</h2>{}</div><div class='tabs'>",if self.detail{"detail"}else{""},avatar(self.me().face),esc(&self.me().name),self.space(),self.my_number(),self.toggle(),if self.tab==Tab::Groups{tool("new-group","new","新建群聊")}else{tool("new","new","新建会话")});
        for (tab, cmd, label) in [
            (Tab::Direct, "direct", "个人"),
            (Tab::Groups, "groups", "群聊"),
            (Tab::Archive, "archive", "已收起"),
        ] {
            s += &button(cmd, label, if tab == self.tab { "on" } else { "" })
        }
        s += "</div>";
        if self.tab == Tab::Groups {
            s+="<div class='join-entry'><button data-group='lookup'>＋ 加入群聊</button><button data-group='list' class='hosted-only'>我的共享群</button></div><div id='shared-rooms'></div>";
        }
        s += "<div class='threads'>";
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
            } else if let Some(f) = self.files.get(&(i, DRAFT)) {
                format!("<em>草稿</em> {}", esc(&f.name))
            } else if !r.draft.is_empty() {
                format!("<em>草稿</em> {}", esc(&r.draft))
            } else if r.call == 1 {
                "视频邀请 · 静默".into()
            } else if silent && !r.peek {
                "消息免打扰".into()
            } else {
                r.messages.last().map_or("写第一条留言".into(), |m| {
                    if m.body.is_empty() {
                        self.files
                            .get(&(i, r.messages.len() - 1))
                            .map_or_else(String::new, |f| format!("[附件] {}", esc(&f.name)))
                    } else {
                        esc(&m.body)
                    }
                })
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
            let title=format!("{}<span class='names'><strong>{}</strong><small>{sub}</small></span><span class='stamp'>{stamp}{mark}</span>",self.room_face(i),name(r));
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
            if self.ai.enabled[0] {
                "个人 API · 仅本次问题"
            } else {
                "本地示例 · 未接入 API"
            }
            .to_string()
        } else if r.invited {
            "私人邀请".into()
        } else if r.request() {
            "初次来信".into()
        } else if let Some(g) = self.managed.get(&i) {
            format!(
                "{} · {}/{} 人",
                groups::THEMES[g.theme].0,
                r.people,
                g.limit
            )
        } else if r.group() {
            format!("群聊 · {} 人", r.people)
        } else if r.expires > 0 {
            "临时联系".into()
        } else {
            "个人聊天".into()
        };
        let mut s=format!("<div class='top'>{}{}<button class='title-btn' data-act='card'><b>{}</b><small>{} · {context}</small></button><div class='row-tools'>",button("back",&icon("arrow"),"back"),self.room_face(i),name(r),self.space());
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
            s+=&format!("<div class='sealed'>{}<h2>陈一邀请你加入{}</h2><p>周日下午见面 · 已有 {} 人<br>加入前不会出现在成员列表里。</p>{}{}</div>",face(r),name(r),r.people,format!("<button class='red' data-group='local-preview' data-number='{}'>查看成员再加入</button>",r.number),btn("decline","忽略邀请"));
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
        if let Some(g) = self.managed.get(&i).filter(|_| !r.archived) {
            write!(s,"<button class='local-code' data-group='local-card' data-number='{}'>本机群 · {}　查看二维码 ↗</button>",r.number,r.number).unwrap();
            if !g.pending.is_empty() {
                s += &actions(
                    &format!("{} 人待接受邀请", g.pending.len()),
                    &btn("card", "查看邀请"),
                );
            } else if r.people == 1 {
                s += &actions("群里目前只有你。", &btn("manage-group", "邀请联系人"));
            }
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
        for (pos, m) in r.messages.iter().enumerate() {
            let mut body = esc(&m.body);
            if let Some(f) = self.files.get(&(i, pos)) {
                body += &media_card(&f.name, &f.key, "")
            }
            if m.kind == EVENT {
                s += &hint(&body);
                continue;
            }
            let mine = m.kind == MINE;
            let face = if mine {
                self.me().face
            } else if matches!(m.kind, AI | GENERATED) {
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
                "<small>橘猫AI助手 · 本地示例</small>"
            } else if m.kind == GENERATED {
                "<small>橘猫AI助手 · API 回复</small>"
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
        if self.ai.active.values().any(|&room| room == i) {
            s += "<p class='hint' role='status'>橘猫AI助手正在思考…</p>";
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
            if let Some(f) = self.files.get(&(i, DRAFT)) {
                s += &hint(&format!("附件 · {}", esc(&f.name)))
            }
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
            s += &btn(
                "api",
                if self.ai.enabled[0] {
                    "管理 API"
                } else {
                    "接入 API"
                },
            );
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
        let mention = if i != CAT && !r.outbound {
            btn("mention", "@橘猫AI助手")
        } else {
            String::new()
        };
        if self.ai.enabled[self.work as usize] && !r.outbound {
            s += &hint(if i == CAT {
                "个人 API 已开启 · 发送本次问题，可能计费"
            } else {
                "仅 @橘猫AI助手 后的提问会发给个人 API，可能计费"
            });
        }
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
        let file = self.files.get(&(i, DRAFT));
        let attach = if i != CAT && file.is_none() {
            format!("<label class='media-pick' title='发送附件'>＋<input type='file' aria-label='发送附件' data-room='{i}' accept='image/png,image/jpeg,image/webp,image/heic,image/heif,.heic,.heif,video/mp4,video/webm,video/quicktime,application/pdf,text/plain'></label>")
        } else {
            String::new()
        };
        let preview = file.map_or(String::new(), |f| media_card(&f.name, &f.key, "detach"));
        write!(s,"<form data-room='{i}'>{preview}{}<div class='tools'>{attach}{mention}<small>{receiver}</small>{}<button class='red' type='submit'>{send}</button></div></form>",entry("写消息",&r.draft,&placeholder,500),tool("send-menu","clock","发送选项")).unwrap();
        s
    }
    fn settings(&self) -> String {
        let mut s=format!("<div class='sheet-page'><div class='heading'><h2>我的</h2>{}</div><div class='profile-box'>{}<div><h2>{}</h2><small>{}号 · {}</small></div>{}</div>",self.toggle(),avatar(self.me().face),esc(&self.me().name),self.space(),self.my_number(),btn("edit","修改资料"));
        s += "<div class='options'>";
        s += &action(
            "api",
            if self.ai.enabled[self.work as usize] {
                "橘猫AI助手 · 管理个人 API"
            } else {
                "橘猫AI助手 · 接入个人 API"
            },
        );
        s += &action("bio", "编辑广场简介");
        s += &action("new-card", "生成送货用的七天临时号");
        s += &action("clock", "离线时钟与示例消息");
        s += &action("present", "开启演示模式");
        s += &action("help", "完整产品使用指引");
        s += "</div><div class='options'>";
        s += &action("vault", "存储空间与归档");
        s += &action("storage-demo", "第 21 幕 · 模拟清理");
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
        s += &action("stories", "返回 22 个对比场景");
        s += "</div></div>";
        s
    }
    fn panel_html(&self) -> String {
        let mut body = String::new();
        let title = match self.panel {
            New => {
                body += &hint("输入六位用户号直接联系，无需加好友。");
                let sample = &self.rooms[if self.work { 5 } else { OTHER }].number;
                write!(body,"<textarea class='find-number' rows='1' inputmode='numeric' maxlength='6' aria-label='用户号' placeholder='试试 {sample}'>{}</textarea>",esc(&self.lookup)).unwrap();
                body += &red("find", "按号码联系");
                body += "<div class='options'>";
                body += &action("new-group", "新建群聊");
                body+="<button class='setting' data-group='lookup'>加入群聊<span>群号 / 扫码 ›</span></button>";
                body += &action("new-card", "生成七天临时号");
                body += "</div><h4>示例联系人</h4>";
                for (i, r) in self.rooms.iter().enumerate().filter(|(_, r)| {
                    r.work == self.work
                        && !r.group()
                        && (r.started || r.outbound)
                        && !r.number.is_empty()
                        && !r.request()
                        && !r.expired(self.now)
                }) {
                    body += &button(
                        &format!("contact-{i}"),
                        &link_profile(r, self.room_face(i)),
                        "contact-option",
                    );
                }
                "开始聊天"
            }
            NewGroup => return self.group_form(),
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
                    body += &link_profile(r, self.room_face(i));
                    body += &self.group_controls(i);
                    if r.group() && !r.expired(self.now) {
                        write!(body,"<button class='setting' data-group='local-card' data-number='{}'>群号与二维码<span>›</span></button>",r.number).unwrap();
                    }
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
                if self.room.is_some_and(|i| self.rooms[i].group()) {
                    "群聊详情"
                } else {
                    "聊天名片"
                }
            }
            Time => {
                body += &hint("普通消息有五秒撤销时间。预约消息可在送出前取消。");
                if let Some(i) = self.room {
                    if self.rooms[i].draft.trim().is_empty()
                        && !self.files.contains_key(&(i, DRAFT))
                    {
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
                    body += &link_profile(r, self.room_face(i));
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
                body+="<div class='guide'><b>用一段对话试试</b><p>给小满发消息，五秒内撤回。点输入框旁的时钟，可以回复后静音。陈一还有一条视频邀请。</p><b>再换个身份</b><p>在生活和工作之间切换，看看各自的草稿、初次来信、群聊和广场。在生活号点「＋」，选择阿简或输入名片上的六位用户号。</p><b>把时间调到深夜</b><p>点右上时钟，快进到 23:00。工作号默认预约到早上。试试到期的临时群和七天号码。</p><b>想要一点安静</b><p>点聊天标题设置免打扰。点盾牌暂时遮住整个应用。本机群不跨设备。共享群通过自托管站点收发，个人 API 只在主动启用后使用。</p></div>";
                body += &action("stories", "回看 22 个对比场景");
                "使用指引"
            }
            Panel::None => return String::new(),
            other => return self.square_panel(other),
        };
        format!("<div class='shade-panel'><section class='modal-card' role='dialog' aria-modal='true' aria-label='{title}'><div class='heading'><h3>{title}</h3>{}</div>{body}</section></div>",tool("close","close","关闭"))
    }
}
fn actions(text: &str, action: &str) -> String {
    format!("<div class='ribbon'>{text} {action}</div>")
}
