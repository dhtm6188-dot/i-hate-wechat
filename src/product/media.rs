//! Media bytes live outside the text snapshot. A draft keeps its binding
//! through scheduling and undo. Only delivery moves it to a message index.
use super::*;
use std::fmt::Write;
pub(super) const DRAFT: usize = usize::MAX;
pub(super) const MAX_FILE: usize = 16 * 1024 * 1024;
#[derive(Clone, Debug, PartialEq)]
pub(super) struct FileRef {
    pub name: String,
    pub key: String,
}
pub(super) fn descriptor(s: &str) -> Option<(&str, usize, &str)> {
    let mut f = s.strip_prefix("media1:")?.split(':');
    let id = f.next()?;
    let bytes = f.next()?.parse::<usize>().ok()?;
    let mime = f.next()?;
    if f.next().is_some()
        || id.len() != 64
        || !id
            .bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
        || !(1..=MAX_FILE).contains(&bytes)
        || !matches!(
            mime,
            "image/png"
                | "image/jpeg"
                | "image/webp"
                | "video/mp4"
                | "video/webm"
                | "video/quicktime"
                | "application/pdf"
                | "text/plain"
        )
    {
        return None;
    }
    Some((id, bytes, mime))
}
pub(super) fn valid_name(s: &str) -> bool {
    !s.is_empty() && s.len() <= 400 && !s.contains(['/', '\\']) && !s.chars().any(char::is_control)
}
fn wire(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('\n', "\\n")
        .replace('\t', "\\t")
        .replace('\r', "\\r")
}

impl Desk {
    pub(super) fn media_inventory(&self, export: bool) -> String {
        let mut out = String::new();
        for (i, r) in self.rooms.iter().enumerate() {
            if !r.started || r.sealed() || r.invited || (export && self.work != r.work) {
                continue;
            }
            let draft = self.files.contains_key(&(i, DRAFT));
            let target = r.writable(self.now) && i != CAT && !draft;
            let mut bytes =
                r.draft.len() + r.notice.len() + r.pending.as_ref().map_or(0, |p| p.text.len());
            for (n, m) in r.messages.iter().enumerate() {
                bytes += m.body.len();
                if export {
                    writeln!(out, "T\t{i}\t{n}\t{}\t{}\t{}", m.at, m.kind, wire(&m.body)).unwrap()
                }
            }
            writeln!(
                out,
                "R\t{i}\t{}\t{}\t{bytes}\t{}\t{}\t{}",
                r.work as u8,
                target as u8,
                wire(&r.name),
                wire(&r.notice),
                r.group() as u8
            )
            .unwrap();
        }
        for (&(i, n), f) in &self.files {
            let room = &self.rooms[i];
            if export && (room.work != self.work || room.invited || room.sealed() || n == DRAFT) {
                continue;
            }
            let pos = if n == DRAFT {
                "draft".into()
            } else {
                n.to_string()
            };
            writeln!(
                out,
                "F\t{i}\t{pos}\t{}\t{}\t{}",
                room.work as u8,
                wire(&f.name),
                f.key
            )
            .unwrap()
        }
        for (i, (p, m)) in self.posts.iter().zip(&self.board.items).enumerate() {
            if export && p.work != self.work {
                continue;
            }
            let space = p.work as u8;
            let bytes = p.text.len()
                + m.draft.len()
                + m.replies.iter().map(|r| r.text.len()).sum::<usize>();
            writeln!(out, "P\t{i}\t{space}\t{bytes}").unwrap();
            if export {
                writeln!(
                    out,
                    "T\tboard\t{i}\t{}\tpost\t{}\t{}",
                    p.at,
                    wire(&p.text),
                    wire(self.author_name(p.author))
                )
                .unwrap();
                for reply in &m.replies {
                    writeln!(
                        out,
                        "T\tboard\t{i}\t{}\treply\t{}\t{}",
                        reply.at,
                        wire(&reply.text),
                        wire(self.author_name(reply.author))
                    )
                    .unwrap()
                }
            }
            if !m.data.is_empty() {
                writeln!(out, "F\tboard\t{i}\t{space}\t{}\t{}", wire(&m.file), m.data).unwrap()
            }
        }
        if !export {
            for (space, m) in self.board.writing.iter().enumerate() {
                writeln!(
                    out,
                    "P\tdraft\t{space}\t{}",
                    self.profiles[space].post.len()
                )
                .unwrap();
                if !m.data.is_empty() {
                    writeln!(
                        out,
                        "F\tboard\tdraft\t{space}\t{}\t{}",
                        wire(&m.file),
                        m.data
                    )
                    .unwrap()
                }
            }
        }
        out
    }
    pub(super) fn bind(&mut self, page: Page, target: &str, file: FileRef) -> bool {
        if !valid_name(&file.name) || descriptor(&file.key).is_none() || self.showcase {
            return false;
        }
        if target == "post" {
            if page != Plaza || self.panel != Panel::Compose {
                return false;
            }
            let m = &mut self.board.writing[self.work as usize];
            m.file = file.name;
            m.data = file.key;
            return true;
        }
        let Ok(i) = target.parse::<usize>() else {
            return false;
        };
        if !self
            .rooms
            .get(i)
            .is_some_and(|r| i != CAT && r.work == self.work && r.writable(self.now))
            || self.files.contains_key(&(i, DRAFT))
        {
            return false;
        }
        self.files.insert((i, DRAFT), file);
        true
    }
}
#[no_mangle]
pub extern "C" fn inventory(export: u32) -> *const u8 {
    VIEW.with(|v| {
        let mut v = v.borrow_mut();
        v.output = v.app.desk.media_inventory(export != 0);
        v.output.as_ptr()
    })
}
#[no_mangle]
pub extern "C" fn bind_file() -> u32 {
    VIEW.with(|v| {
        let mut v = v.borrow_mut();
        let text = std::mem::take(&mut v.input);
        let mut parts = text.splitn(3, '\n');
        let (Some(target), Some(name), Some(key)) = (parts.next(), parts.next(), parts.next())
        else {
            return 0;
        };
        let page = v.app.page;
        v.app.desk.bind(
            page,
            target,
            FileRef {
                name: name.into(),
                key: key.into(),
            },
        ) as u32
    })
}
#[no_mangle]
pub extern "C" fn migrate_media() -> u32 {
    VIEW.with(|v| {
        let mut v = v.borrow_mut();
        let input = std::mem::take(&mut v.input);
        let Some((old, new)) = input.split_once('\n') else {
            return 0;
        };
        if !old.starts_with("data:") || descriptor(new).is_none() {
            return 0;
        }
        let b = &mut v.app.desk.board;
        for m in b.items.iter_mut().chain(b.writing.iter_mut()) {
            if m.data == old {
                m.data = new.into()
            }
        }
        1
    })
}

// Receives only disposable entries, never originals. Expire idle copies first,
// then evict the least recently used copies until the budget is satisfied.
fn evictions(mut entries: Vec<(usize, u64, u64)>, now: u64, ttl: u64, limit: u64) -> Vec<usize> {
    entries.sort_by_key(|&(_, t, _)| t);
    let mut total = entries.iter().map(|e| e.2).sum::<u64>();
    let mut remove = vec![];
    for (i, used, bytes) in entries {
        if now.saturating_sub(used) >= ttl || total > limit {
            total -= bytes;
            remove.push(i)
        }
    }
    remove
}
#[no_mangle]
pub extern "C" fn cache_plan(now: f64, ttl: f64, limit: f64) -> *const u8 {
    VIEW.with(|v| {
        let mut v = v.borrow_mut();
        let text = std::mem::take(&mut v.input);
        let entries = text
            .lines()
            .enumerate()
            .filter_map(|(n, line)| {
                let (a, b) = line.split_once(':')?;
                Some((n, a.parse().ok()?, b.parse::<u64>().ok()?.min(1 << 30)))
            })
            .collect();
        v.output = evictions(entries, now as u64, ttl as u64, limit as u64)
            .into_iter()
            .map(|n| n.to_string())
            .collect::<Vec<_>>()
            .join(",");
        v.output.as_ptr()
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn expiry_then_lru_limits_only_regenerable_bytes() {
        let entries = vec![(0, 99, 10), (1, 6, 10), (2, 80, 15)];
        assert_eq!(evictions(entries.clone(), 100, 50, 25), vec![1]);
        assert_eq!(evictions(entries.clone(), 100, 50, 20), vec![1, 2]);
        assert_eq!(evictions(entries, 100, 50, 0), vec![1, 2, 0]);
    }
}
