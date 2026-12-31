use super::super::groups::THEMES;
use super::*;

// Small, two-tone illustrations keep adjacent themes distinguishable without emoji fonts.
fn drawing(i: usize) -> String {
    let (ink, tint, art) = match i {
        0 => (
            "#408273",
            "#cceddf",
            r##"<path d="M6 8h17a4 4 0 0 1 4 4v9a4 4 0 0 1-4 4H13l-6 5v-5a4 4 0 0 1-4-4v-9a4 4 0 0 1 3-4Z"/><path fill="#fff2bd" d="M19 18h14q4 0 4 4v7q0 4-4 4v4l-6-4h-8q-4 0-4-4v-7q0-4 4-4Z"/><path d="M9 14h11m1 11h10m-10 4h6"/>"##,
        ),
        1 => (
            "#976140",
            "#ffe2c3",
            r##"<rect x="4" y="8" width="31" height="27" rx="4"/><path fill="#edab79" d="M4 16V12q0-4 4-4h23q4 0 4 4v4Z"/><path d="M12 4v7M27 4v7M10 22h3m4 0h3m5 0h3m-18 6h3m4 0h3"/><circle cx="30" cy="29" r="8" fill="#fff8dc"/><path d="M30 25v4l3 2"/>"##,
        ),
        2 => (
            "#4e7796",
            "#d7e8f6",
            r##"<path d="M7 11h5l3-5h10l3 5h5q4 0 4 4v15q0 4-4 4H7q-4 0-4-4V15q0-4 4-4Z"/><circle cx="20" cy="22" r="9" fill="#fff9eb"/><circle cx="20" cy="22" r="5" fill="#adcde4"/><path d="M30 16h3m-15 4 2-1"/>"##,
        ),
        3 => (
            "#a96558",
            "#ffe1d5",
            r##"<path d="M11 7q-3 2 0 5t0 5M18 4q-3 2 0 5t0 5m7-1L35 4M25 18l13-8" fill="none"/><path d="M3 19h34q-2 14-17 14T3 19Z"/><path d="M13 32v4h14v-4M5 24h30"/><path fill="#fff4cf" d="M3 18h34v3H3Z"/>"##,
        ),
        4 => (
            "#8875a6",
            "#e5dbf6",
            r##"<rect x="4" y="7" width="28" height="25" rx="6"/><path d="M13 16c0-7 11-6 10 0-1 4-6 2-6 6m0 4h.2"/><circle cx="30" cy="29" r="8" fill="#ffebb5"/><path d="M26 29l3 3 5-6"/>"##,
        ),
        _ => (
            "#518578",
            "#ceeae0",
            r##"<rect x="6" y="6" width="28" height="31" rx="4"/><rect x="14" y="3" width="12" height="7" rx="2" fill="#ffdf9f"/><path d="M11 17l2 2 4-5m-6 12 2 2 4-5m4-6h7m-7 9h7"/><path fill="#f7ae9a" d="m23 31 12-12 4 4-12 12-6 2Z"/>"##,
        ),
    };
    format!("<svg class='group-art' viewBox='0 0 42 42' stroke='{ink}' fill='{tint}' stroke-width='1.7' stroke-linecap='round' stroke-linejoin='round' aria-hidden='true'>{art}</svg>")
}
impl Desk {
    pub(super) fn room_face(&self, i: usize) -> String {
        self.managed.get(&i).map_or_else(
            || face(&self.rooms[i]),
            |g| format!("<span class='group-cover'>{}</span>", drawing(g.theme)),
        )
    }
    pub(super) fn group_form(&self) -> String {
        let g = &self.plan.data;
        let edit = self.plan.editing.is_some();
        let mut html=format!("<div class='shade-panel'><section role='dialog' aria-modal='true' aria-label='{}' class='modal-card group-form'><div class='heading'><h3>{}</h3>{}</div><div class='group-fields'>",if edit{"群设置"}else{"新建群聊"},if edit{"群设置"}else{"新建群聊"},tool("close","close","关闭"));
        if !edit {
            html+="<div class='hosted-only group-target'><button type='button' data-group='target-server'>共享群聊</button><button type='button' data-group='target-local'>仅本机</button></div>";
        }
        html += "<div class='theme-grid' role='group' aria-label='群聊主题'>";
        for (n, (name, subtitle, _)) in THEMES.iter().enumerate() {
            write!(html,"<button type='button' data-act='theme-{n}' aria-pressed='{}'>{}<span><b>{name}</b><small>{subtitle}</small></span></button>",n==g.theme,drawing(n)).unwrap();
        }
        let placeholder = format!("例如：{}", THEMES[g.theme].2);
        html += "</div><label class='group-name'>群名";
        html += &entry("群名", &self.lookup, &placeholder, 32);
        html += "</label><div class='group-sizes' role='group' aria-label='人数上限'>";
        for n in [4, 6, 8, 12] {
            write!(
                html,
                "<button type='button' data-act='limit-{n}' aria-pressed='{}'>{n}人</button>",
                n == g.limit
            )
            .unwrap()
        }
        write!(html,"<label>人数上限<input id='group-limit' aria-label='人数上限' inputmode='numeric' type='number' min='2' max='12' step='1' value='{}'> 人</label></div>",g.limit).unwrap();
        html += "<small class='group-tip'>支持 2～12 人，包含你自己。<span class='local-invite-options'>本机群创建后可以调整。</span></small>";
        if !edit {
            html += "<div class='group-expiry'><b>自动归档</b>";
            for (day, cmd, label) in [
                (0, "keep", "长期群"),
                (1, "day", "一天后"),
                (7, "week", "七天后"),
            ] {
                write!(
                    html,
                    "<button type='button' data-act='{cmd}' aria-pressed='{}'>{label}</button>",
                    self.temporary_days == day
                )
                .unwrap()
            }
            html += "</div>"
        }
        html += "<div class='local-invite-options'>";
        write!(html,"<button type='button' data-act='invite-list' aria-expanded='{}' class='invite-toggle'>{} 邀请已有联系人（可选）</button>",self.plan.expanded,if self.plan.expanded{"▾"}else{"▸"}).unwrap();
        html += "<small class='group-tip'>对方接受后才会加入。也可以先建群，稍后再邀请。</small>";
        if self.plan.expanded {
            html += "<div class='invite-choices'>";
            for (i, r) in self
                .rooms
                .iter()
                .enumerate()
                .filter(|(i, _)| self.eligible(*i))
            {
                let joined = g.members.contains(&i);
                let checked = joined || g.pending.contains(&i);
                let state = if joined {
                    "已加入"
                } else if checked
                    && self
                        .plan
                        .editing
                        .and_then(|id| self.managed.get(&id))
                        .is_some_and(|group| group.pending.contains(&i))
                {
                    "待接受"
                } else if checked {
                    "待邀请"
                } else {
                    "可邀请"
                };
                write!(html,"<button type='button' role='checkbox' aria-checked='{checked}' data-act='invite-{i}' {}>{}<span><b>{}</b><small>{state}</small></span><i aria-hidden='true'>{}</i></button>",if joined{"disabled"}else{""},face(r),name(r),if checked{"✓"}else{""}).unwrap()
            }
            html += "</div>"
        }
        html += "</div>";
        if !edit {
            html+="<div class='shared-create-only'><p>使用自托管服务。本机联系人和历史消息不会上传。建好后可以发群号或邀请二维码。</p></div>";
        }
        html += "</div>";
        let status = if edit {
            format!(
                "已有 {} 人 · 预留 {} 个邀请名额",
                1 + g.members.len(),
                g.pending.len()
            )
        } else {
            format!("已选 {} 位联系人", g.pending.len())
        };
        html += "<div class='group-submit'>";
        if !edit {
            html+="<button class='shared-create-only red' data-group='create' type='button'>创建共享群聊</button>"
        }
        write!(
            html,
            "<small>{}号 · {status}</small>{}</div></section></div>",
            self.space(),
            red("create", if edit { "保存设置" } else { "创建群聊" })
        )
        .unwrap();
        html
    }
    pub(super) fn group_controls(&self, id: usize) -> String {
        let Some(g) = self.managed.get(&id) else {
            return String::new();
        };
        let r = &self.rooms[id];
        let mut html = format!(
            "<div class='member-info'><b>{} · {}/{} 人</b>",
            THEMES[g.theme].0, r.people, g.limit
        );
        let mut names = vec![esc(&self.me().name)];
        for i in &g.members {
            names.push(name(&self.rooms[*i]))
        }
        html += &hint(&format!("已加入　{}", names.join("、")));
        if !r.archived {
            for i in &g.pending {
                write!(
                    html,
                    "<div class='pending-join'><span>{} · 待接受</span>{}</div>",
                    name(&self.rooms[*i]),
                    btn(&format!("sample-join-{i}"), "模拟接受")
                )
                .unwrap()
            }
            html += &action("manage-group", "群设置与邀请");
        }
        html + "</div>"
    }
}

#[no_mangle]
pub extern "C" fn group_icon(theme: u32) -> *const u8 {
    VIEW.with(|v| {
        let mut v = v.borrow_mut();
        v.output = drawing(theme as usize);
        v.output.as_ptr()
    })
}
