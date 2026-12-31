//! Optional local snapshot. Only the current model is serialized, never keystrokes
//! or a replay log. Transient panels, clock readings and the tour are excluded.
use super::*;
const VERSION: &str = "IHWD1:";
const LIMIT: usize = 4 * 1024 * 1024;
trait Field: Sized {
    fn put(&self, out: &mut String);
    fn get(input: &mut &str) -> Option<Self>;
}
macro_rules! numbers{
    ($($t:ty),*)=>{$(
        impl Field for $t {
            fn put(&self,o:&mut String){write!(o,"{}:",self).unwrap()}
            fn get(i:&mut &str)->Option<Self>{let(s,t)=i.split_once(':')?;*i=t;s.parse().ok()}
        }
    )*}
}
numbers!(usize, u64, u32, u8, bool);
impl Field for String {
    fn put(&self, o: &mut String) {
        self.len().put(o);
        o.push_str(self)
    }
    fn get(i: &mut &str) -> Option<Self> {
        let n = usize::get(i)?;
        let (s, t) = i.split_at_checked(n)?;
        *i = t;
        Some(s.to_owned())
    }
}
impl<T: Field> Field for Option<T> {
    fn put(&self, o: &mut String) {
        self.is_some().put(o);
        if let Some(v) = self {
            v.put(o)
        }
    }
    fn get(i: &mut &str) -> Option<Self> {
        if bool::get(i)? {
            Some(Some(T::get(i)?))
        } else {
            Some(None)
        }
    }
}
impl<T: Field> Field for Vec<T> {
    fn put(&self, o: &mut String) {
        self.len().put(o);
        for v in self {
            v.put(o)
        }
    }
    fn get(i: &mut &str) -> Option<Self> {
        let n = usize::get(i)?;
        if n > 100_000 || n > i.len() {
            return None;
        }
        let mut values = Vec::new();
        for _ in 0..n {
            values.push(T::get(i)?)
        }
        Some(values)
    }
}
impl Field for Letter {
    fn put(&self, o: &mut String) {
        (*self as usize).put(o)
    }
    fn get(i: &mut &str) -> Option<Self> {
        [Sealed, Ignored, Blocked, Accepted, Replied]
            .get(usize::get(i)?)
            .copied()
    }
}
macro_rules! record{
    ($T:ident:$($k:ident),+)=>{impl Field for $T{
        fn put(&self,o:&mut String){$(self.$k.put(o);)+}
        fn get(i:&mut &str)->Option<Self>{Some($T{$($k:Field::get(i)?),+})}
    }}
}
record!(Room:name,number,face,work,people,started,archived,expires,letter,outbound,invited,draft,messages,pending,muted,peek,unread,quiet_until,notice,acks,ack,call);
record!(Message:kind,body,at);
record!(FileRef:name,key);
record!(Pending:text,due,quiet,scheduled);
record!(Post:work,author,text,liked,at,photo);
record!(Identity:name,face,post);
record!(GroupInfo:theme,limit,members,pending);
record!(Reply:author,text,at);
record!(Meta:topics,question,saved,replies,draft,file,data);
impl Desk {
    pub(crate) fn snapshot(&self) -> String {
        if !self.save {
            return String::new();
        }
        let mut s = VERSION.to_string();
        self.offset.put(&mut s);
        self.work.put(&mut s);
        self.style.put(&mut s);
        self.contact_seq.put(&mut s);
        self.profiles[0].put(&mut s);
        self.profiles[1].put(&mut s);
        self.rooms.put(&mut s);
        self.posts.put(&mut s);
        self.seq.put(&mut s);
        for i in 0..self.rooms.len() {
            self.ranks.get(&i).copied().put(&mut s)
        }
        s.push_str("forum1:");
        self.board.items.put(&mut s);
        self.board.followed.put(&mut s);
        for i in 0..2 {
            self.board.writing[i].put(&mut s);
            self.board.bios[i].put(&mut s)
        }
        s.push_str("groups1:");
        self.own_numbers[0].put(&mut s);
        self.own_numbers[1].put(&mut s);
        self.managed.len().put(&mut s);
        for (id, data) in &self.managed {
            id.put(&mut s);
            data.put(&mut s);
        }
        if !self.files.is_empty() {
            s.push_str("media1:");
            self.files.len().put(&mut s);
            for ((room, pos), file) in &self.files {
                room.put(&mut s);
                pos.put(&mut s);
                file.put(&mut s)
            }
        }
        s
    }
    pub(crate) fn restore(s: &str, wall: u64) -> Option<Self> {
        if s.len() > LIMIT {
            return None;
        }
        let mut s = s.strip_prefix(VERSION)?;
        let mut d = Self {
            offset: Field::get(&mut s)?,
            work: Field::get(&mut s)?,
            style: Field::get(&mut s)?,
            contact_seq: Field::get(&mut s)?,
            profiles: [Field::get(&mut s)?, Field::get(&mut s)?],
            rooms: Field::get(&mut s)?,
            posts: Field::get(&mut s)?,
            seq: Field::get(&mut s)?,
            save: true,
            wall,
            ..Default::default()
        };
        if d.offset > DAY * 36500
            || d.rooms.len() < 14
            || d.seq > u64::MAX / 2
            || d.style >= REPLIES.len()
            || d.contact_seq > d.rooms.len()
            || d.posts
                .iter()
                .any(|p| p.author != usize::MAX && p.author >= d.rooms.len())
        {
            return None;
        }
        // Built-in contacts use the current product name. Do not edit message history.
        d.rooms[CAT].name = NAMES[CAT].to_owned();
        for (i, r) in d.rooms.iter().enumerate() {
            if r.people > 1_000_000 || r.unread > 1_000_000 || r.acks > 1_000_000 {
                return None;
            }
            if let Some(rank) = Option::<u64>::get(&mut s)? {
                d.ranks.insert(i, rank);
            }
        }
        d.board = Board::seed(&d.posts);
        if !s.is_empty() {
            s = s.strip_prefix("forum1:")?;
            d.board.items = Field::get(&mut s)?;
            d.board.followed = Field::get(&mut s)?;
            for i in 0..2 {
                d.board.writing[i] = Field::get(&mut s)?;
                d.board.bios[i] = Field::get(&mut s)?
            }
            if d.board.items.len() != d.posts.len()
                || d.board
                    .items
                    .iter()
                    .chain(d.board.writing.iter())
                    .any(|item| !item.valid())
            {
                return None;
            }
            for (p, m) in d.posts.iter().zip(&d.board.items) {
                if m.replies.iter().any(|r| {
                    r.author != ME && !d.rooms.get(r.author).is_some_and(|a| a.work == p.work)
                }) {
                    return None;
                }
            }
        }
        if !s.is_empty() {
            s = s.strip_prefix("groups1:")?;
            d.own_numbers = [Field::get(&mut s)?, Field::get(&mut s)?];
            let count = usize::get(&mut s)?;
            if count > d.rooms.len() {
                return None;
            }
            for _ in 0..count {
                let id = usize::get(&mut s)?;
                let group = d.rooms.get(id)?;
                let data = GroupInfo::get(&mut s)?;
                if id < 14 || !data.valid() || group.people != 1 + data.members.len() {
                    return None;
                }
                let mut seen = std::collections::BTreeSet::new();
                for &i in data.members.iter().chain(data.pending.iter()) {
                    let r = d.rooms.get(i)?;
                    if i == CAT
                        || r.group()
                        || r.work != group.work
                        || r.expires > 0
                        || r.outbound
                        || r.request()
                        || !r.started
                        || !seen.insert(i)
                    {
                        return None;
                    }
                }
                if d.managed.insert(id, data).is_some() {
                    return None;
                }
            }
            if !s.is_empty() {
                s = s.strip_prefix("media1:")?;
                let count = usize::get(&mut s)?;
                if count > 100_000 {
                    return None;
                }
                for _ in 0..count {
                    let i = usize::get(&mut s)?;
                    let n = usize::get(&mut s)?;
                    let r = d.rooms.get(i)?;
                    if n != DRAFT && n >= r.messages.len() {
                        return None;
                    }
                    let f = FileRef::get(&mut s)?;
                    if !media::valid_name(&f.name)
                        || media::descriptor(&f.key).is_none()
                        || d.files.insert((i, n), f).is_some()
                    {
                        return None;
                    }
                }
                if !s.is_empty() {
                    return None;
                }
            }
        } else {
            // Earlier versions used a fixed three-person group with two sample contacts.
            for (i, r) in d.rooms.iter().enumerate().skip(14) {
                if r.group() && r.people == 3 {
                    let members = if r.work { vec![5, 7] } else { vec![0, 1] };
                    d.managed.insert(
                        i,
                        GroupInfo {
                            members,
                            ..Default::default()
                        },
                    );
                }
            }
        }
        d.assign_numbers();
        d.now = wall + d.offset;
        d.process();
        d.switch(Tab::Direct);
        Some(d)
    }
}
