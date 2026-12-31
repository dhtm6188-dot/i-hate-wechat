//! Standalone, in-memory exercises for moments 06–22. No OS or network actions.
use super::{
    avatar, button, esc, line, row,
    rules::{Rules, AFTER},
    top,
};

#[derive(Default, PartialEq)]
enum Delivery {
    #[default]
    Draft,
    Holding,
    Sent,
}
#[derive(Default, PartialEq)]
enum Choice {
    #[default]
    Pending,
    Yes,
    No,
}
#[derive(Default, PartialEq)]
enum Schedule {
    #[default]
    Ready,
    Queued,
    Done,
    Now,
}
#[derive(Default, PartialEq)]
enum Card {
    #[default]
    Ready,
    Active,
    Expired,
}

#[derive(Default)]
pub(super) struct Experiments {
    work_view: bool,
    delivery: Delivery,
    message: Option<String>,
    topic: Option<String>,
    topic_sent: bool,
    call: Choice,
    confirmed: bool,
    schedule: Schedule,
    ended: bool,
    files: bool,
    invitation: Choice,
    opened: Option<bool>,
    card: Card,
    unread: bool,
    snoozed: bool,
    replied: bool,
    liked: bool,
    vacation: bool,
    presenting: bool,
    original: bool,
    storage: super::storage::Storage,
}
const WRONG: &str = "周六七天见！";
const QUESTION: &str = "在吗？";
const DINNER: &str = "周六晚饭想吃什么？有空再回就好。";
fn mini(cmd: &str, label: &str) -> String {
    button(cmd, label, "mini")
}
fn minor(cmd: &str, label: &str) -> String {
    button(cmd, label, "minor")
}
fn actions(body: String) -> String {
    format!("<div class='p-actions'>{body}</div>")
}
fn note(text: &str) -> String {
    format!("<div class='aside-note'>{text}</div>")
}
fn input(label: &str, value: &str) -> String {
    format!(
        "<textarea class='try-input' aria-label='{label}' maxlength='60'>{}</textarea>",
        esc(value)
    )
}
fn boxline(id: usize, text: &str, mine: bool) -> String {
    format!("<div class='sample-msg'>{}</div>", line(id, text, mine))
}
fn person(id: usize, name: &str, desc: &str) -> String {
    format!(
        "<div class='person-card'>{}<strong>{name}</strong><small>{desc}</small></div>",
        avatar(id)
    )
}
fn checked(title: &str, text: &str) -> String {
    format!("<div class='result'><i>✓</i><strong>{title}</strong><small>{text}</small></div>")
}
fn post(name: &str, id: usize, body: &str, meta: &str) -> String {
    format!(
        "<div class='post-card'>{}<div><b>{name}</b><p>{body}</p><small>{meta}</small></div></div>",
        avatar(id)
    )
}
fn toggle(a: &str, b: &str, active: bool) -> String {
    format!(
        "<div class='switcher'>{}{}</div>",
        button("view-life", a, if !active { "pick" } else { "" }),
        button("view-work", b, if active { "pick" } else { "" })
    )
}
impl Experiments {
    pub(super) fn update(&mut self, num: usize, cmd: &str, text: &str, leaving: bool) {
        let draft = || text.chars().take(60).collect::<String>();
        if num == 7
            && self.delivery == Delivery::Draft
            && (leaving || matches!(cmd, "hold" | "stories" | "after"))
        {
            self.message = Some(draft());
        }
        if num == 8 && !self.topic_sent && (leaving || matches!(cmd, "ask" | "stories" | "after")) {
            self.topic = Some(draft());
        }
        // Switching away cancels a pending mock delivery.
        if leaving && num == 7 && self.delivery == Delivery::Holding {
            self.delivery = Delivery::Draft;
        }
        match (num, cmd) {
            (6, "view-work") => self.work_view = true,
            (6, "view-life") => self.work_view = false,
            (7, "hold") if self.delivery == Delivery::Draft && !text.trim().is_empty() => {
                self.delivery = if AFTER.undo_seconds == 0 {
                    Delivery::Sent
                } else {
                    Delivery::Holding
                }
            }
            (7, "undo") if self.delivery == Delivery::Holding => self.delivery = Delivery::Draft,
            (7, "deliver") if self.delivery == Delivery::Holding => self.delivery = Delivery::Sent,
            (7, "again") => {
                self.delivery = Delivery::Draft;
                self.message = None
            }
            (8, "example") => self.topic = Some(DINNER.into()),
            (8, "ask") if !text.trim().is_empty() => self.topic_sent = true,
            (8, "again") => {
                self.topic = None;
                self.topic_sent = false
            }
            (9, "call-yes") => self.call = Choice::Yes,
            (9, "call-no") => self.call = Choice::No,
            (9, "again") => self.call = Choice::Pending,
            (10, "confirm-notice") => self.confirmed = !self.confirmed,
            (11, "queue") => self.schedule = Schedule::Queued,
            (11, "morning") if self.schedule == Schedule::Queued => self.schedule = Schedule::Done,
            (11, "now") => self.schedule = Schedule::Now,
            (11, "again") => self.schedule = Schedule::Ready,
            (12, "finish") => self.ended = true,
            (12, "files") if self.ended => self.files = !self.files,
            (12, "again") => {
                self.ended = false;
                self.files = false
            }
            (13, "join") => self.invitation = Choice::Yes,
            (13, "skip") => self.invitation = Choice::No,
            (13, "again") => self.invitation = Choice::Pending,
            (14, "open-person") => self.opened = Some(AFTER.lock_on_press),
            (14, "open-group") => self.opened = Some(false),
            (14, "again") => self.opened = None,
            (15, "issue") => self.card = Card::Active,
            (15, "expire") if self.card == Card::Active => self.card = Card::Expired,
            (15, "again") => self.card = Card::Ready,
            (16, "peek") => self.unread = !self.unread,
            (17, "snooze") => {
                self.replied = true;
                self.snoozed = !self.snoozed
            }
            (17, "again") => {
                self.replied = false;
                self.snoozed = false
            }
            (18, "like") => self.liked = !self.liked,
            (19, "avatar") => self.vacation = !self.vacation,
            (20, "share") => self.presenting = !self.presenting,
            (22, "quality") => self.original = !self.original,
            (21, cmd) => self.storage.update(cmd),
            _ => {}
        }
    }
    pub(super) fn render(&self, num: usize, r: &Rules, example_number: &str) -> String {
        let s = match num {
            6 => self.audience(r.shared_audience),
            7 => self.undo(r.undo_seconds),
            8 => self.ask(r.prompt_for_topic),
            9 => self.video(r.ring_immediately),
            10 => self.notice(r.inline_receipts),
            11 => self.night(r.send_at_night),
            12 => self.archive(r.archive_at_end),
            13 => self.join(r.join_by_default),
            14 => self.target(r.lock_on_press),
            15 => self.number(r.contact_days, example_number),
            16 => self.mute(r.badge_when_muted),
            17 => self.reply(r.offer_snooze),
            18 => self.like(r.public_likes),
            19 => self.avatar(r.shared_avatar),
            20 => self.share(r.show_private_preview),
            21 => self.storage.render(r.preview_cleanup),
            22 => self.quality(r.keep_original),
            _ => unreachable!(),
        };
        format!("<div class='experiment'>{s}</div>")
    }
    fn quality(&self, keep: bool) -> String {
        let sharp = keep && self.original;
        let label = if sharp {
            "原图"
        } else if keep {
            "预览"
        } else {
            "压缩后"
        };
        let state = if sharp { "sharp" } else { "soft" };
        let image = include_str!("../../ui/lake.svg")
            .replace("class=\"lake\"", "")
            .replace("#555066", "#292638")
            .replace("1.15", "1.85");
        let mut s = top(if keep { "聊天广场" } else { "朋友圈" });
        s += &format!("<div class='quality'><b>小满</b><p>看，湖面上有三只鸟！</p><div class='frame {state}'>{image}<span>{label}</span></div><small>湖边的傍晚 · 画质示意</small></div>");
        if keep {
            s += &actions(
                mini(
                    "quality",
                    if sharp {
                        "切回预览"
                    } else {
                        "查看原图"
                    },
                ) + &minor("try-publish", "去广场试发"),
            );
        } else {
            s += &boxline(1, "哪儿有鸟？再发张原图吧。", false);
        }
        s
    }
    fn audience(&self, shared: bool) -> String {
        let mut s = top(if shared { "朋友圈" } else { "我的广场" });
        if !shared {
            s += &toggle("生活号", "工作号", self.work_view)
        }
        if shared || !self.work_view {
            s += &post(
                "小溪",
                7,
                "今天的晚霞。<div class='sunset'></div>",
                if shared {
                    "刚刚 · 公开"
                } else {
                    "刚刚 · 仅生活号可见"
                },
            );
            if shared {
                s += &boxline(5, "你不是在看手机吗？怎么没回我？", false)
            } else {
                s += &note("切到工作号，看看那边的广场。")
            }
        } else {
            s += &post("林溪", 5, "周四十点，读书会见。", "昨天 · 工作号");
            s += &note("这里只有工作号发布的动态。")
        }
        s
    }
    fn undo(&self, seconds: u8) -> String {
        let mut s = top("小满") + &boxline(0, "周六几点碰头？", false);
        if seconds == 0 {
            s += &note("你撤回了一条消息");
            for msg in ["撤了什么？", "我还没看见。", "怎么啦？"] {
                s += &boxline(0, msg, false)
            }
            return s;
        }
        let value = self.message.as_deref().unwrap_or(WRONG);
        match self.delivery {
            Delivery::Draft => {
                s += &note(if self.message.is_some() {
                    "已退回草稿，可以改字再发。"
                } else {
                    "「七天」写错了，试试发送后撤销。"
                });
                s += &actions(input("可编辑的草稿", value) + &mini("hold", "发送"))
            }
            Delivery::Holding => {
                s += &boxline(7, &esc(value), true);
                s+=&actions(format!("<small data-countdown='{seconds}' aria-live='polite'>{seconds} 秒后模拟送出</small>")+&mini("undo","撤回草稿")+&minor("deliver","立即送出"))
            }
            Delivery::Sent => {
                s += &boxline(7, &esc(value), true);
                s += &note("模拟送达 · 撤销窗口已结束");
                s += &actions(minor("again", "重新体验"))
            }
        }
        s
    }
    fn ask(&self, prompt: bool) -> String {
        let mut s = top("陈一");
        if !prompt {
            return s
                + &boxline(7, QUESTION, true)
                + &boxline(1, "在，怎么了？", false)
                + &note("十分钟后")
                + &boxline(7, "帮我搬趟家吧，周六一整天。", true);
        }
        let value = self.topic.as_deref().unwrap_or(QUESTION);
        if self.topic_sent {
            s += &boxline(7, &esc(value), true);
            s += &note("已留下一句话 · 本地演示");
            s += &actions(minor("again", "重新写"))
        } else {
            s += &note("想说什么事？也可以只打个招呼。");
            s += &actions(
                input("写一句来意", value)
                    + &minor("example", "试试直接约晚饭")
                    + &mini("ask", "发送留言"),
            )
        }
        s
    }
    fn video(&self, ring: bool) -> String {
        if ring {
            return format!(
                "{}<div class='calling'>{}<div class='call-buttons'><i>×</i><i>✓</i></div></div>",
                top("视频通话"),
                person(0, "小满", "邀请你视频通话…")
            );
        }
        let mut s = top("通话邀请") + &person(0, "小满", "在吗？想给你看海边的落日。");
        match self.call {
            Choice::Pending => {
                s += &actions(
                    mini("call-yes", "接受邀请")
                        + &minor("call-no", "先用文字聊")
                        + "<small>静默邀请 · 不调用相机</small>",
                )
            }
            Choice::No => {
                s += &(boxline(7, "我在地铁上，先打字吧。", true)
                    + &actions(minor("again", "重新体验")))
            }
            Choice::Yes => {
                s += &(note("模拟已接通 · 未使用摄像头") + &actions(minor("again", "结束演示")))
            }
        }
        s
    }
    fn notice(&self, inline: bool) -> String {
        let mut s = top("周六志愿者群") + &boxline(5, "周六早上八点，东门集合。", false);
        if inline {
            for i in [1, 3, 0, 7] {
                s += &boxline(i, "收到", false)
            }
            s += &note("还有 79 条「收到」")
        } else {
            let (n, label) = if self.confirmed {
                (84, "撤销确认")
            } else {
                (83, "我收到了")
            };
            s += &format!("<div class='counted'>✓ 已确认 {n} 人</div>");
            s += &actions(
                mini("confirm-notice", label) + "<small>不发群消息，不列未确认名单</small>",
            )
        }
        s
    }
    fn night(&self, instant: bool) -> String {
        let mut s = top("项目小组");
        let body = "请把封面日期改到周五。";
        if instant {
            return s
                + &note("凌晨 1:08")
                + &boxline(5, body, false)
                + &boxline(1, "好的，我现在改。", false);
        }
        match self.schedule {
            Schedule::Ready => {
                s += &note("凌晨 1:08 · 工作号");
                s += &format!("<div class='memo'>{body}</div>");
                s += &actions(mini("queue", "预约上午 9:00") + &minor("now", "有急事，立即发"))
            }
            Schedule::Queued => {
                s += &checked("已预约 · 尚未送出", "今天 09:00 · 收件人当地时间");
                s += &actions(mini("morning", "模拟到早上九点") + &minor("again", "取消预约"))
            }
            _ => {
                s += &note(if self.schedule == Schedule::Done {
                    "上午 9:00 · 模拟送达"
                } else {
                    "凌晨 1:08 · 模拟送达"
                });
                s += &boxline(7, body, true);
                s += &actions(minor("again", "重新体验"))
            }
        }
        s
    }
    fn archive(&self, archive: bool) -> String {
        let mut s = top("春季交流会");
        if !archive {
            return s
                + &note("两年前 · 会议结束")
                + &boxline(5, "感谢大家，下次再见！", false)
                + &note("今天")
                + &boxline(3, "限时团购，进群领券！", false);
        }
        if !self.ended {
            s += &note("临时群 · 今天 18:00 自动归档");
            s += &boxline(5, "资料放在群里，会后也能找到。", false);
            s += &actions(mini("finish", "模拟会议结束"))
        } else {
            s += &note("已归档 · 不再接收新消息");
            if self.files {
                s += "<div class='memo'>会议纪要.pdf<br>现场合影.jpg</div>"
            }
            s += &actions(
                mini(
                    "files",
                    if self.files {
                        "收起资料"
                    } else {
                        "查看保留的资料"
                    },
                ) + &minor("again", "重新体验"),
            )
        }
        s
    }
    fn join(&self, automatic: bool) -> String {
        if automatic {
            return top("周末相亲局（36）")
                + &note("陈一邀请你加入了群聊")
                + &boxline(1, "来，大家欢迎一下小溪！", false)
                + &boxline(3, "欢迎欢迎！", false);
        }
        let mut s = top("私人邀请") + &person(1, "周末相亲局", "陈一邀请 · 35 人 · 周日下午见面");
        match self.invitation {
            Choice::Pending => s += &actions(mini("join", "加入群聊") + &minor("skip", "忽略邀请")),
            Choice::Yes => {
                s += &(note("已加入 · 群成员变为 36 人") + &actions(minor("again", "重新体验")))
            }
            Choice::No => {
                s += &(note("已忽略 · 群里没有新通知") + &actions(minor("again", "重新体验")))
            }
        }
        s
    }
    fn target(&self, locked: bool) -> String {
        if !locked {
            return top("项目全员群（128）")
                + &note("新消息刚把工作群顶到了第一行")
                + &boxline(7, "想你了。", true)
                + &boxline(5, "？", false);
        }
        if let Some(personal) = self.opened {
            let mut s = top(if personal {
                "小满"
            } else {
                "项目全员群（128）"
            });
            s += &note(if personal {
                "列表刚刚重排，仍然打开了小满。"
            } else {
                "发送前再看一眼收件人。"
            });
            if !personal {
                s += "<div class='warning'>工作群 · 128 人</div>"
            }
            s += &format!(
                "<div class='memo'>{}</div>",
                if personal {
                    "想你了。　· 草稿"
                } else {
                    "给群里写点什么…"
                }
            );
            return s + &actions(minor("again", "返回列表"));
        }
        top("最近聊天")
            + &button("open-person", &row(0, "周六见！", "18:41"), "pick-row")
            + &button("open-group", &row(6, "周老师：开会了", "18:40"), "pick-row")
            + &note("按住小满，试试列表突然重排。也可以直接点群聊。")
    }
    fn number(&self, days: Option<u8>, example_number: &str) -> String {
        let mut s = top("送货联系");
        let Some(days) = days else {
            return s
                + &boxline(3, "留个号码，到楼下我联系你。", false)
                + &boxline(7, "这是我的私人号。", true)
                + &note("一年后")
                + &boxline(3, "新款沙发到货，了解一下？", false);
        };
        match self.card {
            Card::Ready => {
                s += &(boxline(3, "留个号码，到楼下我联系你。", false)
                    + &actions(mini("issue", &format!("生成 {days} 天临时号"))))
            }
            Card::Active => {
                s+=&format!("<div class='ticket'>送货专用 · 示例<b>{example_number}</b>双方可见 · 有效期 {days} 天</div>");
                s += &actions(mini("expire", "模拟到期"))
            }
            Card::Expired => {
                s += &(checked("临时号已到期", "不能再通过它联系，售后可走订单。")
                    + &actions(minor("again", "重新体验")))
            }
        }
        s
    }
    fn mute(&self, badge: bool) -> String {
        let mut s = top("群聊");
        if badge || self.unread {
            s += &format!(
                "<div class='muted-group'>{}<b>99+</b></div>",
                row(4, "有人分享了照片", "16:20")
            );
            s += &format!(
                "<div class='muted-group'>{}<b>38</b></div>",
                row(6, "整理了一份表格", "昨天")
            );
            s += &note(if badge {
                "消息免打扰已开启"
            } else {
                "暂时查看 · 消息还在"
            })
        } else {
            s += &row(4, "已静音", "");
            s += &row(6, "已静音", "");
            s += &note("静音时也隐藏未读数")
        }
        if !badge {
            s += &actions(mini(
                "peek",
                if self.unread {
                    "重新隐藏"
                } else {
                    "查看未读数"
                },
            ))
        }
        s
    }
    fn reply(&self, offer: bool) -> String {
        let mut s = top("陈一") + &boxline(1, "地址发你了，看到了吗？", false);
        if !offer {
            return s
                + &boxline(7, "收到了！", true)
                + &boxline(1, "对了，你最近怎么样？", false)
                + &boxline(1, "要不要打个电话？", false);
        }
        if self.replied {
            s += &boxline(7, "收到了！", true);
            if self.snoozed {
                s += &note("模拟已发送 · 这段会话静音一小时");
                s += &actions(minor("snooze", "恢复提醒"))
            } else {
                s += &note("提醒已恢复 · 消息不会重复发送");
                s += &actions(minor("again", "重新体验"))
            }
        } else {
            s += "<div class='memo'>收到了！　· 草稿</div>";
            s += &actions(
                mini("snooze", "回复并静音一小时") + "<small>只有自己能看见静音设置</small>",
            )
        }
        s
    }
    fn like(&self, public: bool) -> String {
        let mut s = top("生活广场")
            + &post(
                "小满",
                0,
                "今天的海。<div class='sunset'></div>",
                "今天 17:38",
            );
        if public {
            return s
                + "<div class='likes'>♡ 陈一、阿哲、小溪</div>"
                + &boxline(1, "我的照片你怎么没点赞？", false);
        }
        s += &actions(
            mini(
                "like",
                if self.liked {
                    "♥ 取消喜欢"
                } else {
                    "♡ 喜欢"
                },
            ) + if self.liked {
                "<small>已私下回应小满，其他人看不到。</small>"
            } else {
                "<small>只告诉作者，不公开名单或总数。</small>"
            },
        );
        s
    }
    fn avatar(&self, shared: bool) -> String {
        let mut s = top("我的头像");
        let work = if shared { 0 } else { 5 };
        let life = if shared || self.vacation { 0 } else { 5 };
        for (id, name, sub) in [
            (life, "小溪", "生活号"),
            (work, if shared { "小溪" } else { "林溪" }, "工作号"),
        ] {
            s += &format!(
                "<div class='contact'>{}<div><b>{name}</b><small>{sub}</small></div></div>",
                avatar(id)
            )
        }
        if shared {
            s += &note("换上旅行照，工作群里也跟着换了。")
        } else {
            s += &actions(
                mini(
                    "avatar",
                    if self.vacation {
                        "换回原头像"
                    } else {
                        "生活号换旅行照"
                    },
                ) + "<small>只修改生活号，工作号保持原样。</small>",
            )
        }
        s
    }
    fn share(&self, private: bool) -> String {
        let exposed = private || !self.presenting;
        let mut s = top("项目汇报");
        s+="<div class='projection'><b>季度进展</b><div><i></i><i></i><i></i><i></i><i></i></div></div>";
        if exposed {
            s+=&format!("<div class='toast-demo'>{}<div><b>妈妈</b><small>你的复查报告出来了吗？</small></div></div>",avatar(1))
        } else {
            s += &note("演示中 · 聊天通知和预览已隐藏")
        }
        if !private {
            s += &actions(
                mini(
                    "share",
                    if self.presenting {
                        "结束演示并恢复"
                    } else {
                        "开启演示模式"
                    },
                ) + "<small>只模拟本应用内的显示变化</small>",
            )
        }
        s
    }
}

#[cfg(test)]
mod tests {
    use super::super::rules::{BEFORE, DIFF};
    use super::*;

    #[test]
    fn every_experiment_has_a_distinct_action_and_rule() {
        let mut x = Experiments::default();
        let commands = [
            "view-work",
            "hold",
            "example",
            "call-no",
            "confirm-notice",
            "queue",
            "finish",
            "skip",
            "open-person",
            "issue",
            "peek",
            "snooze",
            "like",
            "avatar",
            "share",
            "pick-cache",
            "quality",
        ];
        for (num, cmd) in (6..=22).zip(commands) {
            let before = x.render(num, &BEFORE, "123456");
            let after = x.render(num, &AFTER, "123456");
            assert_ne!(DIFF[num - 1].0, DIFF[num - 1].1);
            assert_ne!(before, after);
            assert!(after.contains(&format!("data-act='{cmd}'")));
            x.update(num, cmd, "示例文字", false);
            assert_ne!(after, x.render(num, &AFTER, "123456"), "unchanged {num}");
            assert_eq!(
                before,
                x.render(num, &BEFORE, "123456"),
                "left side changed {num}"
            );
        }
    }
    #[test]
    fn holding_is_not_delivery() {
        let mut x = Experiments::default();
        x.update(7, "hold", "<em>七点</em>", false);
        assert!(x.render(7, &AFTER, "123456").contains("&lt;em&gt;七点"));
        x.update(7, "undo", "", false);
        x.update(7, "deliver", "", false);
        assert!(x.delivery == Delivery::Draft);
        x.update(7, "hold", "七点", false);
        x.update(7, "next-scene", "", true);
        assert!(x.delivery == Delivery::Draft);
        x.update(7, "hold", "七点", false);
        x.update(7, "deliver", "", false);
        x.update(7, "undo", "", false);
        assert!(x.delivery == Delivery::Sent);
    }
    #[test]
    fn presentation_hides_private_details_only_in_demo() {
        let mut x = Experiments::default();
        x.update(20, "share", "", false);
        for snippet in ["复查报告", "妈妈", "avatar"] {
            assert!(!x.render(20, &AFTER, "123456").contains(snippet));
            assert!(x.render(20, &BEFORE, "123456").contains(snippet));
        }
        x.update(20, "share", "", false);
        assert!(x.render(20, &AFTER, "123456").contains("复查报告"));
    }
    #[test]
    fn cancellation_and_restoring_notifications_do_not_send_again() {
        let mut x = Experiments::default();
        x.update(11, "queue", "", false);
        x.update(11, "again", "", false);
        x.update(11, "morning", "", false);
        assert!(x.schedule == Schedule::Ready);
        x.update(17, "snooze", "", false);
        x.update(17, "snooze", "", false);
        assert!(x.replied && !x.snoozed);
        assert_eq!(
            x.render(17, &AFTER, "123456").matches("收到了！").count(),
            1
        );
    }
}
