//! The web bridge holds credentials. Rust only passes explicit prompts to it.
use super::*;
use std::collections::{BTreeSet, VecDeque};
#[derive(Default)]
pub(super) struct Assistant {
    pub(super) enabled: [bool; 2],
    pub(super) work_style: usize,
    pub(super) authorized: BTreeSet<usize>,
    pub(super) active: BTreeMap<u32, usize>,
    jobs: VecDeque<(usize, bool, usize, String)>,
    serial: u32,
}
pub(super) fn question(id: usize, r: &Room, text: &str) -> Option<String> {
    if r.outbound {
        return None;
    }
    if id == CAT {
        return Some(text.trim().to_owned());
    }
    // Preserve the first-mention boundary, including older saved drafts.
    let prompt = ["@橘猫AI助手", "@橘猫同学"]
        .into_iter()
        .filter_map(|tag| text.split_once(tag))
        .min_by_key(|(prefix, _)| prefix.len())?
        .1;
    Some(prompt.trim().to_owned())
}
impl Assistant {
    pub(super) fn enqueue(&mut self, id: usize, work: bool, style: usize, body: String) {
        self.jobs.push_back((id, work, style, body))
    }
}
#[no_mangle]
pub extern "C" fn identity() -> u32 {
    VIEW.with(|v| v.borrow().app.desk.work as u32)
}
#[no_mangle]
pub extern "C" fn voice() -> u32 {
    VIEW.with(|v| {
        let v = v.borrow();
        let d = &v.app.desk;
        if d.work {
            d.ai.work_style as u32
        } else {
            d.style as u32
        }
    })
}
#[no_mangle]
pub extern "C" fn configure_ai(work: u32, on: u32, style: u32) {
    VIEW.with(|v| {
        let mut v = v.borrow_mut();
        let d = &mut v.app.desk;
        let work = work != 0;
        // Never route an already scheduled question to a newly added endpoint.
        d.ai.authorized.retain(|i| d.rooms[*i].work != work);
        d.ai.enabled[work as usize] = on != 0;
        if work {
            d.ai.work_style = (style as usize).min(2)
        } else {
            d.style = (style as usize).min(2)
        };
    });
}
#[no_mangle]
pub extern "C" fn next_job() -> *const u8 {
    VIEW.with(|v| {
        let mut v = v.borrow_mut();
        let ai = &mut v.app.desk.ai;
        let msg = if let Some((room, work, style, text)) = ai.jobs.pop_front() {
            ai.serial = ai.serial.wrapping_add(1);
            ai.active.insert(ai.serial, room);
            format!("{}\n{}\n{style}\n{text}", ai.serial, work as u8)
        } else {
            String::new()
        };
        v.output = msg;
        v.output.as_ptr()
    })
}
#[no_mangle]
pub extern "C" fn complete_job(job: u32, ok: u32) -> u32 {
    VIEW.with(|v| {
        let mut v = v.borrow_mut();
        let result = std::mem::take(&mut v.input);
        let d = &mut v.app.desk;
        let Some(id) = d.ai.active.remove(&job) else {
            return 0;
        };
        let room = &mut d.rooms[id];
        if !room.expired(d.now) && !room.sealed() {
            room.push(
                if ok != 0 { GENERATED } else { EVENT },
                &cut(&result, 10000),
                d.now,
            );
            if d.room != Some(id) || !d.detail {
                room.unread += 1
            }
            d.bump(id)
        }
        1
    })
}
