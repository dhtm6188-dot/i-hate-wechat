//! Offline invitation lookup. No conversation text, pending contacts, personal
//! numbers or other identities cross this boundary.
use super::*;
impl Desk {
    fn local_group(&self, code: &str) -> Option<usize> {
        self.rooms
            .iter()
            .position(|r| r.number == code && r.group() && r.started && r.work == self.work)
    }
    pub(super) fn accept_number(&mut self, number: &str, page: &mut Page) {
        let Some(i) = self.local_group(number) else {
            return;
        };
        if self.rooms[i].expired(self.now) {
            return;
        }
        if self.rooms[i].invited {
            self.in_room(i, "join")
        } else {
            self.open(i)
        }
        *page = Chats
    }
    fn preview_group(&self, number: &str) -> String {
        let Some(i) = self.local_group(number) else {
            return String::new();
        };
        let r = &self.rooms[i];
        if r.expired(self.now) {
            return "expired".into();
        }
        let clean = |s: &str| s.replace(['\n', '\r'], " ");
        let mut names = Vec::new();
        if !r.invited {
            names.push(clean(&self.me().name))
        }
        let (theme, limit, held) = if let Some(g) = self.managed.get(&i) {
            for id in &g.members {
                names.push(clean(&self.rooms[*id].name))
            }
            (g.theme, g.limit, g.pending.len())
        } else {
            // The original large demonstration rooms have synthetic members.
            let known = if r.work {
                vec!["周老师", "林可"]
            } else {
                vec!["陈一", "小满", "阿哲", "阿南"]
            };
            names.extend(known.into_iter().map(str::to_owned));
            while names.len() < r.people {
                names.push(format!("示例成员 {:02}", names.len() + 1))
            }
            names.truncate(r.people);
            (
                if r.work { 5 } else { 1 },
                r.people + usize::from(r.invited),
                0,
            )
        };
        let expiry = if r.expires == 0 {
            "长期群".into()
        } else {
            format!("{} 到期", self.when(r.expires))
        };
        format!(
            "{}\n{theme}\n{limit}\n{held}\n{expiry}\n{}\n{}",
            clean(&r.name),
            u8::from(!r.invited),
            names.join("\n")
        )
    }
}
#[no_mangle]
pub extern "C" fn group_preview(code: u32) -> *const u8 {
    VIEW.with(|v| {
        let mut v = v.borrow_mut();
        let d = &v.app.desk;
        v.output = if code == 0 {
            d.me().name.clone()
        } else if code == 1 {
            d.rooms
                .iter()
                .find(|r| r.work == d.work && r.invited && r.started && !r.expired(d.now))
                .map(|r| r.number.clone())
                .unwrap_or_default()
        } else {
            d.preview_group(&code.to_string())
        };
        v.output.as_ptr()
    })
}
