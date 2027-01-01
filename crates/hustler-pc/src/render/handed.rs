//! Whether a list may still go to a queue of the card, for whoever gave it something that must last until then. (After Darner's `handed.rs`,
//! GPL-3.0-or-later.)
use std::sync::atomic::{
    AtomicBool,
    Ordering::{Acquire, Release},
};
use std::sync::{Arc, Mutex, MutexGuard, Weak};

/// One list, open until it was sent or thrown away.
#[derive(Clone, Debug)]
pub(super) struct Handed(Arc<AtomicBool>);

impl Handed {
    pub(super) fn is_open(&self) -> bool {
        self.0.load(Acquire)
    }
}

/// The lists somebody asks about that are still open, by their numbers ([`super::recorder::Open::name`]).
static ASKED: Mutex<Vec<(u64, Weak<AtomicBool>)>> = Mutex::new(Vec::new());
static ANY: AtomicBool = AtomicBool::new(false);

fn asked() -> MutexGuard<'static, Vec<(u64, Weak<AtomicBool>)>> {
    ASKED.lock().unwrap_or_else(|e| e.into_inner())
}

/// What becomes of the open list `number`.
pub(super) fn of(number: u64) -> Handed {
    let mut all = asked();
    if let Some(there) = all.iter().find(|(n, _)| *n == number).and_then(|(_, open)| open.upgrade()) {
        return Handed(there);
    }
    all.retain(|(_, open)| open.strong_count() != 0);
    let open = Arc::new(AtomicBool::new(true));
    all.push((number, Arc::downgrade(&open)));
    ANY.store(true, Release);
    Handed(open)
}

/// List `number` goes to a queue, or is thrown away.
pub(super) fn gone(number: u64) {
    if !ANY.load(Acquire) {
        return;
    }
    let mut all = asked();
    all.retain(|(n, open)| {
        if *n != number {
            return true;
        }
        if let Some(open) = open.upgrade() {
            open.store(false, Release);
        }
        false
    });
    ANY.store(!all.is_empty(), Release);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_list_is_open_until_it_is_gone() {
        // (Numbers no list has: other tests run beside this one.)
        let [a, b] = [u64::MAX, u64::MAX - 1];
        let (first, second, same) = (of(a), of(b), of(a));
        assert!([&first, &second, &same].iter().all(|l| l.is_open()));
        gone(a);
        assert!(!first.is_open() && !same.is_open() && second.is_open());
        gone(b);
        assert!(!second.is_open());
    }
}
