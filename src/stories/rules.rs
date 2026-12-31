//! Both sides are our own local reconstructions. No external client is inspected.
//! Rust compiles the choices and also emits the exact field initializers shown in the UI.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Footer {
    TimelineLine,
    ContactButton,
}
use Footer::*;

macro_rules! comparisons {
    ($($field:ident : $kind:ty = $before:expr => $after:expr;)+) => {
        pub(super) struct Rules { $(pub $field: $kind),+ }
        pub(super) const BEFORE: Rules = Rules { $($field: $before,)+ };
        pub(super) const AFTER: Rules = Rules { $($field: $after,)+ };
        pub(super) const DIFF: &[(&str,&str)] = &[$((
            concat!(stringify!($field), ": ", stringify!($before), ","),
            concat!(stringify!($field), ": ", stringify!($after), ",")
        )),+];
    }
}

// One entry per scene, in tour order.
comparisons! {
    profile_footer: Footer = TimelineLine => ContactButton;
    show_typing: bool = true => false;
    require_friendship: bool = true => false;
    delete_contact: bool = true => false;
    show_subscriptions: bool = true => false;
    shared_audience: bool = true => false;
    undo_seconds: u8 = 0 => 5;
    prompt_for_topic: bool = false => true;
    ring_immediately: bool = true => false;
    inline_receipts: bool = true => false;
    send_at_night: bool = true => false;
    archive_at_end: bool = false => true;
    join_by_default: bool = true => false;
    lock_on_press: bool = false => true;
    contact_days: Option<u8> = None => Some(7);
    badge_when_muted: bool = true => false;
    offer_snooze: bool = false => true;
    public_likes: bool = true => false;
    shared_avatar: bool = true => false;
    show_private_preview: bool = true => false;
    preview_cleanup: bool = false => true;
    keep_original: bool = false => true;
}
