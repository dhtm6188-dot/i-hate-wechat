//! A closed, synthetic storage budget in tenths of a gigabyte.
//! No access to the device, chat history, browser storage or real attachments.
use super::{button, top};
use std::fmt::Write;

const CACHE: u16 = 64;
const COPIES: u16 = 32;
const ORIGINALS: u16 = 272;
const TOTAL: u16 = CACHE + COPIES + ORIGINALS;
fn gb(n: u16) -> String {
    format!("{}.{} GB", n / 10, n % 10)
}

#[derive(Default, PartialEq, Eq, Debug)]
enum Step {
    #[default]
    Choose,
    Review,
    Done,
}
#[derive(Default)]
pub(super) struct Storage {
    cache: bool,
    copies: bool,
    step: Step,
}
impl Storage {
    fn selected(&self) -> u16 {
        u16::from(self.cache) * CACHE + u16::from(self.copies) * COPIES
    }
    pub(super) fn update(&mut self, cmd: &str) {
        match (&self.step, cmd) {
            (Step::Choose, "pick-cache") => self.cache = !self.cache,
            (Step::Choose, "pick-copies") => self.copies = !self.copies,
            (Step::Choose, "review-space") if self.selected() > 0 => self.step = Step::Review,
            (Step::Review, "change-space") => self.step = Step::Choose,
            (Step::Review, "apply-space") => self.step = Step::Done,
            (Step::Done, "undo-space") => *self = Self::default(),
            _ => {}
        }
    }
    pub(super) fn render(&self, preview: bool) -> String {
        let mut s = top(if preview {
            "先看看能清什么"
        } else {
            "手机存储空间"
        });
        let chosen = if preview { self.selected() } else { 0 };
        let done = preview && self.step == Step::Done;
        let remaining = TOTAL - chosen;
        let current = if done { remaining } else { TOTAL };
        let label = if done {
            "模拟清理后"
        } else {
            "聊天占用 · 示例数据"
        };
        write!(s,"<div class='storage-demo'><div class='space-total'><small>{label}</small><b>{}</b></div>",gb(current)).unwrap();
        if !preview {
            s+="<div class='space-original'><div><span>聊天记录与附件</span><b>30.4 GB</b></div><div><span>缓存</span><b>6.4 GB</b></div></div>
                <div class='space-thought'>我想删掉群里转过好几次的视频。<br>毕业照只有这一份，能不能留下？</div>
                <small>虚构场景，未读取手机数据</small></div>";
            return s;
        }
        let saved_cache = if done && self.cache { 0 } else { CACHE };
        let saved_copies = if done && self.copies { 0 } else { COPIES };
        write!(s,"<svg class='space-meter' aria-hidden='true' viewBox='0 0 {TOTAL} 13' preserveAspectRatio='none'><rect width='{TOTAL}' height='13' fill='#eeeef2'/><rect width='{ORIGINALS}' height='13' fill='#7f91bc'/><rect x='{ORIGINALS}' width='{saved_cache}' height='13' fill='#30a383'/><rect x='{}' width='{saved_copies}' height='13' fill='#dfa34b'/></svg>",ORIGINALS+saved_cache).unwrap();
        match self.step {
            Step::Choose => {
                for (key, title, n, on) in [
                    ("cache", "临时缓存", CACHE, self.cache),
                    ("copies", "重复副本", COPIES, self.copies),
                ] {
                    write!(s,"<button class='space-item {key}' data-act='pick-{key}' aria-pressed='{on}'><i></i>{title}<span>{}</span><b>{}</b></button>",gb(n),if on{"✓"}else{""}).unwrap()
                }
                write!(s,"<div class='space-item protected'><i></i>聊天与原件<span>{}</span><small>保留</small></div>",gb(ORIGINALS)).unwrap();
                write!(
                    s,
                    "<button class='mini' data-act='review-space' {}>{}</button>",
                    if chosen == 0 { "disabled" } else { "" },
                    if chosen == 0 {
                        "请先选择清理项".to_owned()
                    } else {
                        format!("预览清理 · {}", gb(chosen))
                    }
                )
                .unwrap();
            }
            Step::Review => {
                let what = match (self.cache, self.copies) {
                    (true, true) => "临时缓存和重复副本",
                    (true, false) => "临时缓存",
                    _ => "重复副本",
                };
                write!(s,"<div class='space-check'>仅清理{what}<br>聊天、照片原件和语音都保留。<strong>清理后还占 {}</strong></div>",gb(remaining)).unwrap();
                s += &button("apply-space", &format!("模拟释放 {}", gb(chosen)), "mini");
                s += &button("change-space", "返回修改", "minor");
            }
            Step::Done => {
                write!(s,"<div class='space-check'><strong>已模拟释放 {}</strong>毕业照和家人的语音都还在。</div>",gb(chosen)).unwrap();
                s += &button("undo-space", "还原示例", "mini");
            }
        }
        s += "<small>仅演示，不读取或删除真实文件</small></div>";
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn preview_required_and_originals_never_selected() {
        for (keys, amount) in [
            (vec!["pick-cache"], 64),
            (vec!["pick-copies"], 32),
            (vec!["pick-cache", "pick-copies"], 96),
        ] {
            let mut example = Storage::default();
            let before = example.render(false);
            example.update("review-space");
            assert_eq!(example.step, Step::Choose);
            for k in keys {
                example.update(k)
            }
            example.update("apply-space");
            assert_eq!(example.step, Step::Choose);
            assert_eq!(example.selected(), amount);
            example.update("review-space");
            assert!(example.render(true).contains(&gb(TOTAL - amount)));
            example.update("change-space");
            assert_eq!(example.step, Step::Choose);
            example.update("review-space");
            example.update("apply-space");
            assert_eq!(example.step, Step::Done);
            assert!(TOTAL - example.selected() >= ORIGINALS);
            assert_eq!(example.render(false), before);
            example.update("undo-space");
            assert_eq!(example.selected(), 0);
        }
    }
}
