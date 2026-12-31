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
    m.apply("send", "@橘猫AI助手 hi");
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
    m.apply("compose", "");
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
    assert!(Desk::restore(&data[..data.char_indices().last().unwrap().0], START).is_none());
    let restored = Desk::restore(&data, START + 10).unwrap();
    assert_eq!(restored.rooms[0].messages.last().unwrap().body, "🌊:\nHi");
    assert!(restored.rooms[0].pending.is_none());
    m.apply("save-local", "");
    assert!(m.desk.snapshot().is_empty());
}

#[test]
fn square_drafts_filters_and_interactions_survive_restore() {
    let mut m = start();
    run(&mut m, &["plaza", "compose", "ask-post", "tag-0", "tag-2"]);
    m.apply("close", "周末去散步吗？");
    run(&mut m, &["work", "compose"]);
    assert!(!m.render().contains("周末去散步吗"));
    run(&mut m, &["close", "life", "compose"]);
    assert!(m.render().contains("周末去散步吗"));
    m.apply("publish", "周末去散步吗？");
    assert!(m.desk.board.items[0].question);
    assert_eq!(m.desk.board.items[0].topics, 5);
    run(&mut m, &["mark-0", "discuss-0"]);
    m.apply("reply-post", "去！");
    run(&mut m, &["close", "scope-2"]);
    assert_eq!(m.desk.square_entries(), vec![0]);
    run(&mut m, &["scope-0", "follow-0", "scope-1"]);
    assert_eq!(m.desk.square_entries(), vec![1]);
    run(&mut m, &["reset-filters", "me", "save-local"]);
    let mut d = Desk::restore(&m.desk.snapshot(), START).unwrap();
    assert_eq!(d.board.items[0].replies[0].text, "去！");
    assert!(d.board.items[0].saved);
    assert_eq!(d.board.followed, vec![0]);
    d.board.applied = "散步吗".into();
    assert_eq!(d.square_entries(), vec![0]);
    d.work = true;
    assert!(d.square_entries().is_empty());
}
#[test]
fn previous_snapshots_still_open_with_the_new_forum() {
    let mut m = start();
    run(&mut m, &["me", "save-local"]);
    let bytes = m.desk.snapshot();
    let (old, _) = bytes.split_once("forum1:").unwrap();
    let d = Desk::restore(old, START).unwrap();
    assert_eq!(d.posts.len(), d.board.items.len());
}
#[test]
fn only_explicit_ai_questions_leave_the_chat_and_not_on_undo() {
    let mut m = start();
    m.desk.ai.enabled[0] = true;
    m.apply("send", "普通消息");
    run(&mut m, &["deliver-now"]);
    assert!(m.desk.ai.authorized.is_empty());
    m.apply("send", "不要发送这句话 @橘猫AI助手 给个建议");
    assert!(m.desk.ai.authorized.contains(&0));
    m.apply("cancel-send", "");
    assert!(m.desk.ai.authorized.is_empty());
    assert_eq!(
        assistant::question(0, &m.desk.rooms[0], "私人内容 @橘猫AI助手 只发这个"),
        Some("只发这个".into())
    );
    assert!(assistant::question(OUT, &m.desk.rooms[OUT], "@橘猫AI助手 首条留言").is_none());
    assert!(assistant::question(0, &m.desk.rooms[0], "普通聊天").is_none());
    run(&mut m, &["me", "save-local"]);
    let d = Desk::restore(&m.desk.snapshot(), START).unwrap();
    assert_eq!(d.ai.enabled, [false, false]);
}

#[test]
fn renamed_assistant_keeps_old_drafts_and_original_messages() {
    let mut m = start();
    m.desk.save = true;
    m.desk.rooms[CAT].name = "橘猫同学".into();
    let old = "前文 @橘猫同学 周末去哪儿？";
    m.desk.rooms[0].draft = old.into();
    m.desk.rooms[0].push(MINE, old, START);
    let d = Desk::restore(&m.desk.snapshot(), START).unwrap();
    assert_eq!(d.rooms[CAT].name, "橘猫AI助手");
    assert_eq!(d.rooms[0].messages.last().unwrap().body, old);
    for tag in ["@橘猫同学", "@橘猫AI助手"] {
        assert_eq!(
            assistant::question(0, &d.rooms[0], &format!("前文 {tag} 周末去哪儿？")).as_deref(),
            Some("周末去哪儿？")
        );
    }
}

#[test]
fn all_numbers_are_six_digits_unique_and_stable() {
    let mut m = start();
    for _ in 0..30 {
        m.apply("new-card", "")
    }
    run(&mut m, &["new-group", "keep"]);
    m.apply("create", "旅行计划");
    let mut seen = std::collections::HashSet::new();
    for n in m.desk.own_numbers.iter().chain(
        m.desk
            .rooms
            .iter()
            .enumerate()
            .filter(|(i, _)| *i != CAT)
            .map(|(_, r)| &r.number),
    ) {
        assert!(numbers::valid(n));
        assert!(seen.insert(n.clone()));
    }
    m.desk.save = true;
    let restored = Desk::restore(&m.desk.snapshot(), START).unwrap();
    assert_eq!(restored.own_numbers, m.desk.own_numbers);
    for (a, b) in restored.rooms.iter().zip(&m.desk.rooms) {
        assert_eq!(a.number, b.number)
    }
}
#[test]
fn old_ids_migrate_without_editing_real_messages() {
    let mut m = start();
    m.desk.save = true;
    m.desk.rooms[0].number = "6028".into();
    m.desk.rooms[0].push(MINE, "旧号码 6028", START);
    m.desk.rooms[0].draft = "草稿".into();
    let raw = m.desk.snapshot();
    let old = raw
        .strip_suffix("0:")
        .unwrap()
        .rsplit_once("groups1:")
        .unwrap()
        .0;
    let d = Desk::restore(old, START).unwrap();
    assert!(numbers::valid(&d.rooms[0].number));
    assert_eq!(d.rooms[0].draft, "草稿");
    assert_eq!(d.rooms[0].messages.last().unwrap().body, "旧号码 6028");
}
#[test]
fn groups_reserve_places_without_forcing_people_to_join() {
    let mut m = start();
    run(
        &mut m,
        &[
            "new-group",
            "theme-2",
            "keep",
            "invite-0",
            "invite-1",
            "invite-5",
            "invite-3",
        ],
    );
    assert_eq!(m.desk.plan.data.pending, vec![0, 1]);
    for invalid in [0, 1, 2, 13] {
        m.desk.plan.data.limit = invalid;
        m.apply("create", "周末照相馆");
        assert_eq!(m.desk.panel, NewGroup);
    }
    m.desk.plan.data.limit = 3;
    m.apply("create", "周末照相馆");
    let i = m.desk.room.unwrap();
    assert_eq!(m.desk.rooms[i].people, 1);
    assert_eq!(m.desk.managed[&i].theme, 2);
    run(&mut m, &["sample-join-0", "sample-join-0", "sample-join-5"]);
    assert_eq!(m.desk.rooms[i].people, 2);
    assert_eq!(m.desk.managed[&i].pending, vec![1]);
    run(&mut m, &["manage-group", "limit-8"]);
    m.apply("create", "周末照相馆");
    m.desk.save = true;
    let d = Desk::restore(&m.desk.snapshot(), START).unwrap();
    assert_eq!(d.managed[&i].members, vec![0]);
    assert_eq!(d.managed[&i].pending, vec![1]);
    assert_eq!(d.managed[&i].limit, 8);
    assert_eq!(d.rooms[i].people, 2);
}
#[test]
fn group_created_alone_can_invite_later_until_expiry() {
    let mut m = start();
    run(&mut m, &["work", "groups", "new-group", "day"]);
    m.apply("create", "新项目");
    let i = m.desk.room.unwrap();
    assert_eq!(m.desk.rooms[i].people, 1);
    run(&mut m, &["manage-group", "invite-0", "invite-5"]);
    m.apply("create", "新项目");
    assert_eq!(m.desk.managed[&i].pending, vec![5]);
    run(&mut m, &["tomorrow", "sample-join-5"]);
    assert!(m.desk.rooms[i].archived);
    assert_eq!(m.desk.rooms[i].people, 1);
}

#[test]
fn media_reference_follows_scheduling_undo_and_delivery() {
    let mut m = start();
    let key = format!("media1:{}:314:image/jpeg", "a".repeat(64));
    let file = FileRef {
        name: "照片.jpg".into(),
        key: key.clone(),
    };
    assert!(!m.desk.bind(Chats, "5", file.clone()));
    assert!(!m.desk.bind(Chats, "3", file.clone()));
    assert!(m.desk.bind(Chats, "0", file.clone()));
    let n = m.desk.rooms[0].messages.len();
    m.apply("schedule", "明天见");
    assert!(!m.desk.media_inventory(true).contains(&key));
    assert_eq!(m.desk.files.get(&(0, DRAFT)), Some(&file));
    m.apply("cancel-send", "");
    assert_eq!(m.desk.rooms[0].draft, "明天见");
    m.apply("send", "");
    m.apply("deliver-now", "");
    assert_eq!(m.desk.files.get(&(0, n)), Some(&file));
    assert!(!m.desk.files.contains_key(&(0, DRAFT)));
    assert!(m.desk.media_inventory(true).contains(&key));
    m.apply("work", "");
    assert!(!m.desk.media_inventory(true).contains(&key));
    m.desk.save = true;
    let restored = Desk::restore(&m.desk.snapshot(), START).unwrap();
    assert_eq!(restored.files, m.desk.files);
}

#[test]
fn media_descriptors_are_bounded_and_disallow_active_html() {
    let prefix = format!("media1:{}:", "b".repeat(64));
    assert!(media::descriptor(&(prefix.clone() + "9:text/html")).is_none());
    assert!(media::descriptor(&(prefix.clone() + "0:image/png")).is_none());
    for (mime, mib) in [("video/mp4", 512), ("image/png", 64), ("text/plain", 16)] {
        let cap = mib * 1024 * 1024;
        assert!(media::descriptor(&format!("{prefix}{cap}:{mime}")).is_some());
        assert!(media::descriptor(&format!("{prefix}{}:{mime}", cap + 1)).is_none());
    }
    assert!(media::descriptor(&(prefix + "16777216:video/mp4")).is_some());
    assert!(!media::valid_name("../notes.txt"));
}
