use super::*;
const START: u64 = 100 * DAY + 16 * HOUR;
fn start() -> Model {
    let mut m = Model::default();
    m.desk.clock(START);
    m.apply("product", "");
    m
}
fn run(m: &mut Model, commands: &[&str]) {
    for c in commands {
        m.apply(c, "")
    }
}
#[test]
fn sealed_means_no_preview_and_no_reply() {
    let mut m = start();
    run(&mut m, &["inbox", "open-3"]);
    for cmd in [
        "ignore", "accept", "restore", "block", "accept", "restore", "send",
    ] {
        m.apply(cmd, "cannot bypass");
        assert!(!m.render().contains("胶片"));
        assert!(m.desk.rooms[NOTE].pending.is_none());
    }
    m.apply("accept", "");
    assert!(m.render().contains("胶片"));
    assert_eq!(m.desk.rooms[NOTE].letter, Some(Accepted));
    m.apply("send", "你好");
    m.apply("cancel-send", "");
    assert_eq!(m.desk.rooms[NOTE].draft, "你好");
    assert_eq!(m.desk.tab, Tab::Inbox);
    m.apply("send", "你好");
    m.apply("deliver-now", "");
    assert_eq!(m.desk.tab, Tab::Direct);
}
#[test]
fn no_second_note_or_fake_reply() {
    let mut m = start();
    run(&mut m, &["plaza", "write"]);
    m.apply("send", "@橘猫同学 hi");
    m.apply("deliver-now", "");
    m.apply("send", "more");
    assert_eq!(m.desk.rooms[OUT].messages.len(), 1);
    assert!(m.desk.rooms[OUT].pending.is_none());
    m.apply("sample-reply", "");
    assert!(m.desk.rooms[OUT].writable(m.desk.now));
}
#[test]
fn queue_keeps_its_recipient_across_switches() {
    let mut m = start();
    m.apply("send", "生活消息");
    m.apply("work", "");
    assert!(!m.render().contains("生活消息"));
    assert!(!m.desk.clock(START + 4));
    assert!(m.desk.clock(START + 5));
    m.apply("tick", "工作草稿");
    assert_eq!(m.desk.rooms[5].draft, "工作草稿");
    assert_eq!(m.desk.rooms[0].messages.last().unwrap().body, "生活消息");
    assert!(!m.desk.clock(START + 6));
    m.apply("life", "工作草稿");
    assert!(!m.render().contains("工作草稿"));
}
#[test]
fn delivery_order_and_expiry_are_deterministic() {
    let mut m = start();
    run(&mut m, &["work", "night"]);
    m.apply("send", "明天开会");
    let due = m.desk.rooms[5].pending.as_ref().unwrap().due;
    assert_eq!(due, 101 * DAY + 9 * HOUR);
    m.apply("life", "");
    m.apply("morning", "");
    assert_eq!(m.desk.rooms[5].messages.last().unwrap().at, due);
    m.apply("new-card", "");
    let id = m.desk.room.unwrap();
    m.apply("send", "到楼下了");
    m.apply("seven", "");
    let r = &m.desk.rooms[id];
    assert!(r.archived);
    assert_eq!(r.messages.last().unwrap().body, "到楼下了");
    run(&mut m, &["restore", "send"]);
    assert!(m.desk.rooms[id].archived);
    assert!(m.desk.rooms[10].archived);
}
#[test]
fn invitations_and_announcements_are_private_actions() {
    let mut m = start();
    run(&mut m, &["groups", "open-9"]);
    assert_ne!(m.desk.room, Some(INVITE));
    run(&mut m, &["inbox", "open-9", "join"]);
    assert_eq!(m.desk.tab, Tab::Groups);
    assert_eq!(m.desk.rooms[INVITE].people, 36);
    let l = m.desk.rooms[INVITE].messages.len();
    run(&mut m, &["ack", "ack"]);
    assert!(!m.desk.rooms[INVITE].ack);
    assert_eq!(l, m.desk.rooms[INVITE].messages.len());
    let mut m = start();
    run(&mut m, &["inbox", "open-9", "decline", "groups"]);
    assert!(!m.render().contains("相亲"));
    assert_eq!(m.desk.rooms[INVITE].people, 35)
}
#[test]
fn mute_suppresses_badges_and_auto_expires() {
    let mut m = start();
    run(&mut m, &["groups", "open-4", "mute", "inject"]);
    assert!(!m.render().contains("class='badge'"));
    m.apply("peek-4", "");
    assert!(m.render().contains("class='badge'"));
    m.apply("mute", "");
    m.apply("send-quiet", "收到");
    run(&mut m, &["deliver-now", "inject"]);
    assert!(!m.render().contains("class='badge'"));
    m.apply("hour", "");
    assert!(m.render().contains("class='badge'"));
    assert_eq!(
        m.desk.rooms[4]
            .messages
            .iter()
            .filter(|m| m.body == "收到")
            .count(),
        1
    )
}
#[test]
fn screen_privacy_and_identity_scope() {
    let mut m = start();
    run(&mut m, &["me", "edit"]);
    m.apply("apply-profile", "小栗子");
    m.apply("plaza", "");
    m.apply("publish", "<script>晚安</script>");
    assert!(m.render().contains("&lt;script&gt;"));
    assert!(m.render().contains("小栗子"));
    m.apply("like-1", "");
    assert!(m.render().contains("仅作者可见"));
    m.apply("work", "");
    assert!(!m.render().contains("小栗子"));
    assert!(!m.render().contains("晚安"));
    m.apply("life", "");
    m.apply("present", "");
    assert!(!m.render().contains("小栗子"));
    m.apply("present", "");
    assert!(m.render().contains("晚安"));
}
#[test]
fn archived_keeps_messages_and_private_draft() {
    let mut m = start();
    m.apply("hide", "改天见 😊");
    assert!(m.desk.rooms[0].archived);
    run(&mut m, &["archive", "open-0", "restore"]);
    assert_eq!(m.desk.rooms[0].draft, "改天见 😊");
    assert!(m.render().contains("周六去看海"));
}
#[test]
fn opt_in_snapshot_round_trips_and_rejects_truncation() {
    let mut m = start();
    assert!(m.desk.snapshot().is_empty());
    m.apply("send", "🌊:\nHi");
    run(&mut m, &["me", "save-local"]);
    let data = m.desk.snapshot();
    assert!(!data.is_empty());
    assert!(Desk::restore(&data[..data.len() - 2], START).is_none());
    let restored = Desk::restore(&data, START + 10).unwrap();
    assert_eq!(restored.rooms[0].messages.last().unwrap().body, "🌊:\nHi");
    assert!(restored.rooms[0].pending.is_none());
    m.apply("save-local", "");
    assert!(m.desk.snapshot().is_empty());
}
