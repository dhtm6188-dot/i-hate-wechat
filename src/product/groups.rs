//! Only locally created groups are managed here. Demonstration rooms may
//! represent larger groups and keep their original participant counts.
use super::*;

pub(super) const THEMES: [(&str, &str, &str); 6] = [
    ("日常闲聊", "分享近况，聊聊生活", "今天也聊两句"),
    ("周末约伴", "约时间，一起出门", "周六骑行小队"),
    ("兴趣同好", "交流爱好，分享作品", "街头摄影小组"),
    ("美食探店", "找好店，约顿饭", "周五吃点好的"),
    ("互助问答", "提个问题，互相帮忙", "邻里互助群"),
    ("一起做事", "分工协作，跟进进度", "搬家计划小组"),
];
#[derive(Clone)]
pub(super) struct GroupInfo {
    pub theme: usize,
    pub limit: usize,
    pub members: Vec<usize>,
    pub pending: Vec<usize>,
}
impl Default for GroupInfo {
    fn default() -> Self {
        Self {
            theme: 0,
            limit: 12,
            members: vec![],
            pending: vec![],
        }
    }
}
#[derive(Default)]
pub(super) struct GroupPlan {
    pub editing: Option<usize>,
    pub data: GroupInfo,
    pub expanded: bool,
}
impl GroupInfo {
    pub fn reserved(&self) -> usize {
        1 + self.members.len() + self.pending.len()
    }
    pub fn valid(&self) -> bool {
        self.theme < THEMES.len() && (2..=12).contains(&self.limit) && self.reserved() <= self.limit
    }
}
impl Desk {
    pub(super) fn eligible(&self, i: usize) -> bool {
        self.rooms.get(i).is_some_and(|r| {
            i != CAT
                && r.work == self.work
                && r.started
                && !r.request()
                && !r.outbound
                && !r.group()
                && r.expires == 0
        })
    }
    fn save_group(&mut self, page: &mut Page) {
        let data = &self.plan.data;
        let name = self.lookup.trim().to_string();
        if name.is_empty() {
            self.feedback = "请填写群名。".into();
            return;
        }
        if !(2..=12).contains(&data.limit) {
            self.feedback = "人数上限需为 2 至 12 的整数。".into();
            return;
        }
        if !data.valid() {
            self.feedback = format!("成员和待接受邀请共需 {} 个名额。", data.reserved());
            return;
        }
        if !data.pending.iter().all(|&i| self.eligible(i)) {
            self.feedback = "邀请名单已变化，请重新选择。".into();
            return;
        }
        let id = if let Some(id) = self.plan.editing {
            if !self.managed.contains_key(&id)
                || self.rooms[id].archived
                || self.rooms[id].work != self.work
            {
                return;
            }
            self.rooms[id].name = name;
            id
        } else {
            let expires = if self.temporary_days == 0 {
                0
            } else {
                self.now + self.temporary_days * DAY
            };
            let number = self.new_number();
            self.rooms.push(Room {
                name,
                face: 4,
                work: self.work,
                number,
                started: true,
                people: 1,
                expires,
                ..Default::default()
            });
            let id = self.rooms.len() - 1;
            self.rooms[id].push(EVENT, "群聊已创建", self.now);
            id
        };
        self.managed.insert(id, data.clone());
        self.plan = GroupPlan::default();
        self.bump(id);
        self.open(id);
        *page = Chats;
    }
    pub(super) fn group_command(&mut self, page: &mut Page, cmd: &str) -> bool {
        if cmd == "new-group" {
            self.plan = GroupPlan {
                expanded: true,
                ..Default::default()
            };
            self.temporary_days = 1;
            self.lookup.clear();
            self.panel = NewGroup;
            return true;
        }
        if cmd == "manage-group" || cmd.starts_with("sample-join-") {
            let Some(id) = self
                .room
                .filter(|&id| self.visible(id) && !self.rooms[id].archived)
            else {
                return true;
            };
            let Some(data) = self.managed.get_mut(&id) else {
                return true;
            };
            if cmd == "manage-group" {
                self.plan = GroupPlan {
                    editing: Some(id),
                    data: data.clone(),
                    expanded: true,
                };
                self.lookup = self.rooms[id].name.clone();
                self.panel = NewGroup;
            } else if let Some(who) = cmd
                .strip_prefix("sample-join-")
                .and_then(|n| n.parse::<usize>().ok())
            {
                if let Some(pos) = data.pending.iter().position(|&i| i == who) {
                    if self.rooms[id].people < data.limit {
                        data.pending.remove(pos);
                        data.members.push(who);
                        let name = self.rooms[who].name.clone();
                        self.rooms[id].people += 1;
                        self.rooms[id].push(
                            EVENT,
                            &format!("{name} 已接受邀请 · 本机示例"),
                            self.now,
                        );
                    }
                }
            }
            return true;
        }
        if self.panel != NewGroup {
            return false;
        }
        let arg = |key: &str| cmd.strip_prefix(key).and_then(|n| n.parse::<usize>().ok());
        if let Some(i) = arg("theme-").filter(|&i| i < THEMES.len()) {
            self.plan.data.theme = i;
        } else if let Some(n) = arg("limit-").filter(|n| (2..=12).contains(n)) {
            self.plan.data.limit = n;
        } else if let Some(i) = arg("invite-").filter(|&i| self.eligible(i)) {
            let d = &mut self.plan.data;
            if let Some(pos) = d.pending.iter().position(|&a| a == i) {
                d.pending.remove(pos);
            } else if !d.members.contains(&i) && d.reserved() < d.limit {
                d.pending.push(i)
            } else {
                self.feedback = "已达到人数上限，请先增加名额。".into()
            }
        } else {
            match cmd {
                "invite-list" => self.plan.expanded = !self.plan.expanded,
                "day" => self.temporary_days = 1,
                "week" => self.temporary_days = 7,
                "keep" => self.temporary_days = 0,
                "create" => self.save_group(page),
                _ => return false,
            }
        }
        true
    }
}
// Read the numeric field separately from the group name before a UI action.
#[no_mangle]
pub extern "C" fn group_limit(n: u32) {
    VIEW.with(|v| {
        let mut v = v.borrow_mut();
        let d = &mut v.app.desk;
        if d.panel == NewGroup {
            d.plan.data.limit = n as usize
        }
    });
}
