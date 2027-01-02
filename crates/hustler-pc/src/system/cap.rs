//! How large the pool of what is streamed may be while the card is over-full ("Streamed resources" in docs/PC_SYSTEM.md).
//!
//! The engine takes things out of its pool when nobody wants them any more, or when the pool is full. In the flat, with the city around it, more and more
//! is wanted and hardly anything goes: the pool filled to 3.8 of its 4 GB, and the card had 0.9 GB more than Windows gives. Coarser textures and objects
//! drawn less far do not end that. So when textures are as coarse as they get the pool itself gets smaller, a little each second, and the engine makes room in
//! it as it does on a console whose pool is full. It gets it back when the card has room again.

const MIB: u64 = 1 << 20;
/// No smaller than this: what has to be there (the ground, a phone, a map) comes out of the pool, too.
pub(super) const LEAST: u64 = 2048 * MIB;
/// The most it loses in a second. (The engine has to find something to let go.)
const DOWN: u64 = 48 * MIB;
/// What it gets back in a second, and what the card has to have left for that.
const UP: u64 = 16 * MIB;
const ROOM: i64 = 384 << 20;
/// What it gets in a second while the engine is refused something, and what Windows has to give beyond what is in use for that. (Animations and hair come
/// out of the pool as well as textures: on December 30, 2026, a pool held at 3.1 GB refused up to 1,500 lists a second for minutes, with 400 MB free on the
/// card, and what the player did came late. A pool of its own size refused none in the same two streams.)
const WANTED: u64 = 48 * MIB;
const SPARE: i64 = 256 << 20;
/// Above what is in the pool when the engine runs out of ways to make room, and the seconds after that in which the pool gets no smaller. (The first is
/// Yotikz's, `crates/yotikz-gpu/src/pager.rs`; GPL-3.0-or-later.)
const RELIEF: u64 = 192 * MIB;
const CALM: u32 = 30;
/// The engine's watch has seven steps to make room (0 to 6), about one a second. Looks after the last that find nothing are counted, and at three it stops
/// the game (`hustler.exe` +0x2279B64, +0x227A2A1, +0x227A6B0). The steps before the last are its ordinary way to keep a full pool. Waiting for the
/// first count is too late: the next ones came within the same second, up to the third, for a pool that was no smaller (11 minutes in the city each).
const LATE: i32 = 6;
/// More than this over its size, the pool gets no smaller until the engine has followed.
const BEHIND: u64 = 96 * MIB;

#[derive(Clone, Debug)]
pub(super) struct Cap {
    /// The engine's own size, and the least.
    own: u64,
    least: u64,
    pub(super) now: u64,
    /// Seconds until it may get smaller again.
    rests: u32,
}

/// Whether the engine runs out of ways to make room: its watch has taken its last step (`streamed::relieve`).
pub(super) fn runs_out(step: i32, spent: u32) -> bool {
    step >= LATE || spent > 0
}

impl Cap {
    pub(super) fn new(own: u64, least: u64) -> Cap {
        Cap { own, least: least.min(own), now: own, rests: 0 }
    }

    /// A second has passed. `used`: bytes in the pool; `left`: what Windows gives of the card and nobody has yet, below nought: what is over; `coarse`:
    /// whether textures are as coarse as they get. Whether the size is another one now.
    ///
    /// (What is thought to fit is less than Windows gives while OBS runs. The pool does not go by that here: it was held small for minutes with 400 MB free.
    /// See [`Self::fit`].)
    pub(super) fn step(&mut self, used: u64, left: i64, coarse: bool) -> bool {
        let before = self.now;
        let rests = self.rests;
        self.rests = rests.saturating_sub(1);
        if left < 0 && coarse {
            if rests == 0 && used <= self.now.saturating_add(BEHIND) {
                self.now = self.now.min(used).saturating_sub(DOWN.min(left.unsigned_abs())).max(self.least);
            }
        } else if left >= ROOM {
            self.now = (self.now + UP).min(self.own);
        }
        self.now != before
    }

    /// A second in which `over` bytes more are in use than fit beside other programs, and some of them lie outside the card, though Windows says there is
    /// room. It loses them, but no more than a fifth of its own size for that, and nothing in a second in which the engine is refused something
    /// ([`Self::wanted`]): what the player does must not come late. Whether the size is another one now.
    pub(super) fn fit(&mut self, used: u64, over: u64) -> bool {
        let before = self.now;
        let least = self.least.max(self.own / 5 * 4);
        if self.rests == 0 && used <= self.now.saturating_add(BEHIND) && self.now > least {
            self.now = self.now.min(used).saturating_sub(DOWN.min(over)).max(least);
        }
        self.rests = self.rests.saturating_sub(1);
        self.now != before
    }

    /// A second in which the engine was refused something for this size, while Windows gives `room` bytes more than are in use (not below nought): it gets
    /// some if there is enough, and loses nothing. Whether the size is another one now.
    pub(super) fn wanted(&mut self, room: i64) -> bool {
        let before = self.now;
        self.rests = self.rests.saturating_sub(1);
        if room >= SPARE {
            self.now = (self.now + WANTED).min(self.own);
        }
        self.now != before
    }

    /// The engine ran out of ways to make room `spent` times ([`runs_out`]) with `used` bytes in the pool: it gets some, and more the nearer the end is. Whether the size is another one now.
    pub(super) fn relieve(&mut self, used: u64, spent: u32) -> bool {
        let before = self.now;
        self.now = self.now.max(used.saturating_add(RELIEF * u64::from(spent.clamp(1, 4))).min(self.own));
        self.rests = CALM;
        self.now != before
    }

    pub(super) fn whole(&self) -> bool {
        self.now == self.own
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const OWN: u64 = 3977 * MIB;

    #[test]
    fn the_pool_gets_smaller_only_when_nothing_else_helps() {
        let mut cap = Cap::new(OWN, LEAST);
        assert!(!cap.step(3600 * MIB, -1, false), "other steps come first");
        assert!(!cap.step(3600 * MIB, 0, true), "the card is not over-full");
        assert!(cap.step(3600 * MIB, -(900 << 20), true));
        assert_eq!(cap.now, 3552 * MIB, "from what is in use, not from its size");
        assert!(cap.step(3552 * MIB, -(10 << 20), true));
        assert_eq!(cap.now, 3542 * MIB, "no more than what is over");
    }

    /// The flat on December 27, 2026, from 09:10:00 on (`play.log` of v1.8): seconds, and MiB in the pool, on the card, and given by Windows. The game
    /// went at 30 frames a second up to 6.8 GB and at 20 above 7.2. In these minutes the card had 1.03 MiB more for each MiB more in the pool.
    const FLAT: [(u64, u64, u64, u64); 24] = [
        (0, 2128, 5802, 6386), (15, 2292, 5926, 6369), (30, 2621, 6301, 6535), (45, 3018, 6619, 6530), (60, 3290, 6570, 6543), (75, 3313, 6752, 6530),
        (90, 3419, 6719, 6540), (120, 3296, 6686, 6543), (165, 3366, 6752, 6543), (195, 3334, 6748, 6543), (225, 3180, 6563, 6540), (255, 3399, 6781, 6526),
        (300, 3393, 6751, 6543), (346, 3280, 6722, 6526), (376, 3500, 7194, 6540), (406, 3513, 7306, 6543), (436, 3298, 7008, 6526), (466, 3365, 7066, 6523),
        (481, 3651, 7435, 6537), (496, 3746, 7455, 6528), (511, 3672, 7445, 6546), (541, 3608, 7410, 6528), (572, 3509, 7324, 6526), (587, 3539, 6791, 6374),
    ];

    #[test]
    fn the_flat_stays_within_what_the_card_has() {
        let mut cap = Cap::new(OWN, LEAST);
        let (mut pool, mut most, mut smallest) = (FLAT[0].1, 0, u64::MAX);
        for pair in FLAT.windows(2) {
            let [(from, pool0, card0, _), (to, pool1, card1, given)] = [pair[0], pair[1]];
            for t in from..to {
                let between = |a: u64, b: u64| (a * (to - t) + b * (t - from)) / (to - from);
                let (wants, card) = (between(pool0, pool1), between(card0, card1));
                // The engine takes what it wants as far as there is room, and lets no more go in a second than it was seen to in the city.
                pool = wants.min(cap.now / MIB).max(pool.saturating_sub(40).min(wants));
                let there = card - (wants - pool);
                cap.step(pool * MIB, (given as i64 - there as i64) << 20, there > given);
                if t >= 60 {
                    (most, smallest) = (most.max(there as i64 - given as i64), smallest.min(pool));
                }
            }
        }
        // (In the last second Windows gives 170 MiB less at once.)
        assert!(most <= 160, "{most} MiB more than there is, where it was 930 and 250 were no harm");
        assert!(smallest > 2500, "it needs no more than that: {smallest}");
    }

    #[test]
    fn it_waits_for_the_engine_and_never_goes_below_the_least() {
        let mut cap = Cap::new(OWN, LEAST);
        for _ in 0..200 {
            cap.step(3600 * MIB, i64::MIN, true);
        }
        assert!(cap.now >= (3600 - 96 - 48) * MIB, "nothing went: {}", cap.now / MIB);
        for _ in 0..200 {
            cap.step(cap.now, i64::MIN, true);
        }
        assert_eq!(cap.now, LEAST);
        assert_eq!(Cap::new(1024 * MIB, LEAST).least, 1024 * MIB, "another program's pool stays");
    }

    /// The end of an RTX 5060's game with Yotikz 4.5.1: 2641 of 2641 MiB, everything refused, and the engine's watch stopped the game.
    #[test]
    fn an_engine_without_a_way_out_gets_room_and_keeps_it_for_a_while() {
        let mut cap = Cap { now: 2641 * MIB, ..Cap::new(OWN, LEAST) };
        assert!(cap.relieve(2641 * MIB, 1));
        assert_eq!(cap.now, 2833 * MIB);
        assert!(!cap.relieve(2641 * MIB, 1), "it has that room already");
        assert!((0..CALM).all(|_| !cap.step(2641 * MIB, -(900 << 20), true)), "it is not taken back at once");
        assert!(cap.step(2641 * MIB, -(900 << 20), true));
        assert!(cap.relieve(3950 * MIB, 1) && cap.whole(), "its own size at the most");
        let mut near = Cap { now: 2641 * MIB, ..Cap::new(OWN, LEAST) };
        assert!(near.relieve(2641 * MIB, 2) && near.now == 3025 * MIB, "twice as much one look before the end");
        assert_eq!([(-1, 0), (0, 0), (5, 0), (6, 0), (6, 1), (-1, 1)].map(|(step, spent)| runs_out(step, spent)), [false, false, false, true, true, true]);
    }

    /// December 30, 2026, 07:18 (`play-stream2-1230.log`): 3107 of 3107 MiB, 6273 of 6680 on the card, 15,507 lists refused in ten seconds.
    #[test]
    fn a_pool_that_refuses_gets_room_while_the_card_has_some() {
        let mut cap = Cap { now: 3107 * MIB, ..Cap::new(OWN, LEAST) };
        let (wants, mut pool, mut seconds) = (3400, 3107, 0);
        while pool < wants {
            let room = 6680 - (6273 + pool as i64 - 3107);
            if !cap.wanted(room << 20) {
                break;
            }
            pool = wants.min(cap.now / MIB);
            seconds += 1;
        }
        assert!(pool >= 3250 && seconds <= 6, "{pool} MiB after {seconds} s");
        assert!(6680 - (6273 + pool as i64 - 3107) > 200, "some stays free");
        let now = cap.now;
        assert!(!cap.wanted(SPARE - 1) && cap.now == now, "it neither gets nor loses anything near the end");
        while cap.wanted(SPARE) {}
        assert!(cap.whole());
    }

    /// December 31, 2026, 02:03 (the stream's first game): 3361 MiB in the pool, 6435 on the card, 6157 fit, 390 outside.
    #[test]
    fn what_lies_outside_makes_the_pool_smaller_but_not_by_much() {
        let mut cap = Cap::new(OWN, LEAST);
        let (mut pool, mut seconds) = (3361u64, 0);
        while let over @ 1.. = (6435 + pool - 3361).saturating_sub(6157)
            && cap.fit(pool * MIB, over * MIB)
        {
            pool = pool.min(cap.now / MIB);
            seconds += 1;
        }
        assert_eq!((pool, seconds), (3181, 4), "a fifth of its size at the most");
        assert!(!cap.fit(pool * MIB, 100 * MIB));
        let mut small = Cap { now: 2600 * MIB, ..Cap::new(OWN, LEAST) };
        assert!(!small.fit(2600 * MIB, 100 * MIB) && small.now == 2600 * MIB, "one that is smaller already stays");
        cap.relieve(3181 * MIB, 1);
        let now = cap.now;
        assert!(!cap.fit(3181 * MIB, 100 * MIB) && cap.now == now, "the engine has just run out of ways");
    }

    #[test]
    fn it_gets_its_size_back_when_there_is_room() {
        let mut cap = Cap::new(OWN, LEAST);
        cap.step(3000 * MIB, -(900 << 20), true);
        let small = cap.now;
        assert!(!cap.step(small, ROOM - 1, true) && !cap.whole(), "not before there is enough");
        while cap.step(small, ROOM, false) {}
        assert!(cap.whole() && !cap.step(small, ROOM, false));
    }
}
