//! Local display identifiers. The browser supplies random values; Rust prevents
//! collisions across identities, people, groups and expired temporary numbers.
use super::*;
use std::collections::HashSet;

#[cfg(target_arch = "wasm32")]
fn random_word(slot: u32) -> u32 {
    #[link(wasm_import_module = "env")]
    extern "C" {
        fn number_word(slot: u32) -> u32;
    }
    // The host import receives a slot number only, never a pointer.
    unsafe { number_word(slot) }
}
#[cfg(not(target_arch = "wasm32"))]
fn random_word(slot: u32) -> u32 {
    use std::hash::{BuildHasher, RandomState};
    RandomState::new().hash_one(slot) as u32
}
pub(super) fn valid(s: &str) -> bool {
    s.len() == 6 && !s.starts_with('0') && s.bytes().all(|b| b.is_ascii_digit())
}
fn allocate(used: &mut HashSet<String>, slot: u32) -> String {
    let start = random_word(slot) % 900_000;
    for i in 0..900_000 {
        let number = (100_000 + (start + i) % 900_000).to_string();
        if used.insert(number.clone()) {
            return number;
        }
    }
    unreachable!("local room limit is below the six-digit address space")
}
impl Desk {
    pub(super) fn new_number(&self) -> String {
        let mut used = self
            .rooms
            .iter()
            .map(|r| r.number.clone())
            .chain(self.own_numbers.iter().cloned())
            .collect();
        allocate(&mut used, u32::MAX)
    }
    pub(super) fn assign_numbers(&mut self) {
        let mut used = HashSet::new();
        for (i, s) in self.own_numbers.iter_mut().enumerate() {
            if !valid(s) || !used.insert(s.clone()) {
                *s = allocate(&mut used, i as u32)
            }
        }
        for (i, r) in self.rooms.iter_mut().enumerate() {
            if i == CAT {
                r.number.clear();
                continue;
            }
            if valid(&r.number) && used.insert(r.number.clone()) {
                continue;
            }
            let old = std::mem::take(&mut r.number);
            r.number = allocate(&mut used, if i < 14 { i as u32 + 2 } else { u32::MAX });
            if r.expires != 0 && !r.group() && old.starts_with('T') {
                let marker = format!("临时号 {old} · ");
                for m in &mut r.messages {
                    if m.kind == EVENT && m.body.starts_with(&marker) {
                        m.body = m
                            .body
                            .replacen(&marker, &format!("临时号 {} · ", r.number), 1)
                    }
                }
            }
        }
    }
}
