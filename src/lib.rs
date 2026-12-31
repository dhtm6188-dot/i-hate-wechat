//! Offline chat and the 22-moment tour share one in-memory model. Local saving is opt-in.
mod limits;
mod product;
mod stories;
use product::Desk;
use std::cell::RefCell;
use std::fmt::Write;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Letter {
    Sealed,
    Ignored,
    Blocked,
    Accepted,
    Replied,
}
#[derive(Clone, Copy, PartialEq)]
enum Page {
    Home,
    Chats,
    Plaza,
    Stories,
    Me,
}
use {Letter::*, Page::*};
const NAMES: [&str; 9] = [
    "小满",
    "陈一",
    "橘猫AI助手",
    "阿哲",
    "周六去看海",
    "周老师",
    "项目小组",
    "林可",
    "阿南",
];
const REPLIES: [&str; 3] = [
    "来玩「三张照片」吧！出门散个步，各自拍下最像夏天的三样东西。回来再猜对方拍的是哪条街。",
    "可以试试散步摄影。先定一个主题，比如夏天。各自拍三张照片，回来后交换，再说说选择的理由。",
    "要不要一起出去走一小段？遇见喜欢的光，就停下来拍张照。没有拍到也没关系。",
];
struct Model {
    page: Page,
    story: stories::Show,
    desk: Desk,
}
impl Default for Model {
    fn default() -> Self {
        Self {
            page: Stories,
            story: Default::default(),
            desk: Default::default(),
        }
    }
}
fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}
fn button(cmd: &str, title: &str, class: &str) -> String {
    format!("<button type='button' class='{class}' data-act='{cmd}'>{title}</button>")
}
fn avatar(id: usize) -> String {
    format!("<span aria-hidden='true' class='avatar a{id}'></span>")
}
impl Model {
    fn apply(&mut self, cmd: &str, draft: &str) {
        if cmd == "reset" {
            *self = Self::default();
            return;
        }
        if self.page == Home && cmd.starts_with("scene-") {
            self.open_story(cmd);
        } else if self.page == Stories {
            self.scene_action(cmd, draft);
        }
        if matches!(self.page, Chats | Plaza | Me) {
            self.desk.save_draft(self.page, draft);
        }
        self.desk.process();
        match cmd {
            _ if cmd.starts_with("media-open-") && matches!(self.page, Chats | Plaza) => {
                if let Ok(id) = cmd[11..].parse::<usize>() {
                    self.desk.open(id);
                    self.page = Chats;
                }
            }
            "try-publish" if self.page == Stories => {
                self.desk.act(&mut self.page, "plaza", "");
                self.desk.act(&mut self.page, "compose", "");
            }
            "storage-demo" if self.page == Me => {
                self.desk.close();
                self.open_story("scene-20");
                self.scene_action("after", "");
            }
            "stories" => {
                self.page = Stories;
                self.desk.close()
            }
            "home" => {
                self.page = Home;
                self.desk.close()
            }
            "product" | "chat" => {
                self.page = Chats;
                self.desk.close();
                self.desk.detail = false
            }
            "letter" | "personal" | "work" | "life" | "plaza" => {
                self.desk.act(&mut self.page, cmd, draft)
            }
            _ if matches!(self.page, Chats | Plaza | Me) => {
                self.desk.act(&mut self.page, cmd, draft)
            }
            _ => {}
        }
    }
    fn render(&self) -> String {
        match self.page {
            Stories => self.scenes(),
            Home => String::new(),
            page => self.desk.render(page),
        }
    }
}
#[no_mangle]
pub extern "C" fn clock(seconds: f64) -> u32 {
    VIEW.with(|v| {
        let mut v = v.borrow_mut();
        let d = &mut v.app.desk;
        d.clock(seconds as u64) as u32
    })
}
#[derive(Default)]
struct View {
    app: Model,
    input: String,
    output: String,
}
thread_local! { static VIEW:RefCell<View>=RefCell::default(); }
#[no_mangle]
pub extern "C" fn input(code: u32) {
    if let Some(c) = char::from_u32(code) {
        VIEW.with(|v| v.borrow_mut().input.push(c))
    }
}
#[no_mangle]
pub extern "C" fn run() -> *const u8 {
    VIEW.with(|v| {
        let mut v = v.borrow_mut();
        let input = std::mem::take(&mut v.input);
        let (cmd, draft) = input.split_once('\n').unwrap_or((&input, ""));
        v.app.apply(cmd, draft);
        v.output = v.app.render();
        v.output.as_ptr()
    })
}
#[no_mangle]
pub extern "C" fn size() -> usize {
    VIEW.with(|v| v.borrow().output.len())
}
#[no_mangle]
pub extern "C" fn page() -> u32 {
    VIEW.with(|v| v.borrow().app.page as u32)
}

#[no_mangle]
pub extern "C" fn snapshot() -> *const u8 {
    VIEW.with(|v| {
        let mut v = v.borrow_mut();
        v.output = v.app.desk.snapshot();
        v.output.as_ptr()
    })
}
#[no_mangle]
pub extern "C" fn capture_draft() {
    VIEW.with(|v| {
        let mut v = v.borrow_mut();
        let text = std::mem::take(&mut v.input);
        let p = v.app.page;
        if matches!(p, Chats | Plaza | Me) {
            v.app.desk.save_draft(p, &text)
        }
    })
}
#[no_mangle]
pub extern "C" fn restore(wall: f64) -> u32 {
    VIEW.with(|v| {
        let mut v = v.borrow_mut();
        let input = std::mem::take(&mut v.input);
        if let Some(d) = Desk::restore(&input, wall as u64) {
            v.app.desk = d;
            1
        } else {
            0
        }
    })
}
#[no_mangle]
pub extern "C" fn simulated_now() -> f64 {
    VIEW.with(|v| v.borrow().app.desk.now as f64)
}
