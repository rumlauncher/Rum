use super::*;

const FPS: [f32; 4] = [25.0, 30.0, 60.0, 120.0];

fn fresh<const N: usize>() -> [AtomicU8; N] {
    [const { AtomicU8::new(1) }; N]
}

#[test]
fn rates_are_times_a_second_at_every_frame_rate() {
    let far = FPS.map(|fps| steady(&fresh(), HERTZ, 1.0 / fps));
    assert_eq!(far, [[1, 2], [1, 2], [2, 4], [4, 8]]);
    let levels = FPS.map(|fps| steady(&fresh(), LEVEL_HERTZ, 1.0 / fps));
    assert_eq!((levels[0], levels[2], levels[3]), ([1, 2, 3], [3, 5, 8], [6, 10, 16]));
    assert!(levels[1][0] == 1 && matches!(levels[1][1], 2 | 3) && levels[1][2] == 4, "{:?}", levels[1]);
}

#[test]
fn a_rate_does_not_go_to_and_fro() {
    let held = fresh();
    assert_eq!(steady(&held, [30.0], 1.0 / 78.0), [3]);
    // Between two and three frames.
    for fps in [74.0, 76.0, 72.0, 77.0, 71.0, 80.0] {
        assert_eq!(steady(&held, [30.0], 1.0 / fps), [3], "{fps}");
    }
    assert_eq!(steady(&held, [30.0], 1.0 / 60.0), [2]);
    assert_eq!(steady(&held, [30.0], 1.0 / 5000.0), [63], "as many frames as there is room for");
}

#[test]
fn one_long_frame_hardly_changes_the_step() {
    assert_eq!(evened(0.0, 1.0 / 60.0), 1.0 / 60.0);
    assert!(evened(1.0 / 60.0, 5.0) < 0.022 && evened(0.01, 0.0) > 0.009);
    let settled = (0..200).fold(1.0 / 30.0, |held, _| evened(held, 1.0 / 120.0));
    assert!((settled - 1.0 / 120.0).abs() < 1e-5);
}

#[repr(C, align(16))]
struct Thing([u8; 0xA0]);

fn thing(place: [f32; 3], sector: [i16; 2]) -> Thing {
    let mut thing = Thing([0; 0xA0]);
    place.iter().enumerate().for_each(|(i, along)| thing.0[0x70 + i * 4..][..4].copy_from_slice(&along.to_le_bytes()));
    sector.iter().enumerate().for_each(|(i, square)| thing.0[0x7C + i * 2..][..2].copy_from_slice(&square.to_le_bytes()));
    thing
}

#[test]
fn a_distance_goes_over_the_borders_of_squares() {
    // SAFETY: both have a place where things have theirs.
    let apart = |a: &Thing, b: &Thing| unsafe { distance_squared(a.0.as_ptr(), b.0.as_ptr()) }.sqrt();
    let here = thing([31.0, 1.0, 5.0], [10, -3]);
    assert_eq!(apart(&here, &here), 0.0);
    assert_eq!(apart(&here, &thing([1.0, 1.0, 5.0], [11, -3])), 2.0);
    assert_eq!(apart(&here, &thing([31.0, 31.0, 5.0], [10, -4])), 2.0);
    assert_eq!(apart(&here, &thing([31.0, 1.0, 9.0], [13, 1])), (96.0f32 * 96.0 + 128.0 * 128.0 + 16.0).sqrt());
    assert_eq!(apart(&thing([0.0; 3], [i16::MIN, 0]), &thing([0.0; 3], [i16::MAX, 0])), 65535.0 * 32.0, "no square is too far");
}

#[test]
fn who_fights_is_aimed_at_or_is_near_keeps_the_full_rate() {
    let squared = |metres: f32| metres * metres;
    // Somebody this far away: seen, chosen, fights.
    let of = |metres: f32, seen, chosen, fights| counts_as(squared(metres), seen, chosen, || squared(metres), || fights);
    assert_eq!([of(80.0, true, true, false), of(300.0, true, true, false), of(80.0, false, true, false)], [0.0; 3], "aimed at");
    assert_eq!([of(20.0, true, false, true), of(99.0, true, false, true)], [0.0; 2], "in a fight");
    assert_eq!(of(101.0, true, false, true), squared(101.0));
    assert_eq!(of(80.0, true, false, false), squared(80.0), "nobody special");
    // Near the player, but far from the camera.
    assert_eq!(counts_as(squared(30.0), true, false, || squared(13.0), || false), 0.0);
    assert_eq!(counts_as(squared(30.0), true, false, || squared(15.0), || false), squared(30.0));
    // Out of sight a fight keeps the first level, up to 50 metres. (An unseen thing's score is made less before.)
    let often = counts_as(squared(120.0), false, false, || squared(49.0), || true);
    assert!(often < squared(REACH[2]) && often >= squared(REACH[1]));
    assert_eq!(counts_as(squared(120.0), false, false, || squared(51.0), || true), counts_as(squared(120.0), false, false, || squared(51.0), || false));
}

#[test]
fn a_fight_lasts_until_its_time_and_as_long_as_there_are_foes() {
    assert!(in_a_fight(1001, 1000, [0, 0]) && !in_a_fight(1000, 1000, [0, 0]) && !in_a_fight(0, 1000, [0, 0]));
    assert!(in_a_fight(0, 1000, [1, 0]) && in_a_fight(0, 1000, [0, 2]));
    assert!(in_a_fight(5, u32::MAX - 5, [0, 0]), "the clock begins again");
}

#[test]
fn a_fight_is_known_by_what_somebody_does() {
    let of = |tasks: &[u32]| {
        let marks = tasks.iter().fold(0u64, |marks, task| marks | 1 << (task & 63));
        // (The lower half says other things about each.)
        let entries: Vec<u32> = tasks.iter().map(|task| task << 16 | 0x0A05).collect();
        (tasks_of_a_fight(&entries, marks), tasks_of_a_fight(&entries, 0))
    };
    for task in [0x89, 0xE7, 0x155, 0x156, 0x182, 0x183, 0x18E, 0x19B] {
        assert_eq!(of(&[1, task, 2]), (true, false), "{task:#x}");
    }
    assert_eq!([of(&[0x8C, 0x193]).0, of(&[0xCF, 3, 0xBF]).0], [true; 2]);
    // One of a pair, one with the same mark as another, and none at all.
    assert_eq!([of(&[0x8C]).0, of(&[0x193]).0, of(&[0xBF]).0, of(&[0xCF]).0, of(&[0x8C, 0xCF]).0, of(&[0xC9, 0x15]).0, of(&[]).0], [false; 7]);
}

#[test]
fn near_vehicles_move_in_every_frame() {
    let one_in = |metres: f32, looked, moves| drivers::one_in([2, 4], metres * metres, 5.0, looked, moves, true);
    assert_eq!([one_in(0.0, false, false), one_in(19.0, false, false), one_in(19.0, true, true)], [1; 3]);
    assert_eq!((one_in(29.0, true, true), one_in(31.0, true, true), one_in(31.0, false, true), one_in(31.0, true, false)), (1, 2, 4, 4));
    assert_eq!(drivers::one_in([2, 4], 1e6, 5.0, false, false, false), 2, "what may not be left out for longer");
}

#[test]
fn the_list_of_features_says_what_is_there() {
    assert_eq!(says(&[("a", true), ("b", true)]), "on: a, b");
    assert_eq!(says(&[("a", true), ("b", false)]), "on: a. The engine's own: b");
    assert!(says(&[]).starts_with("NOT THERE") && says(&[("a", false)]).starts_with("NOT THERE"));
}

mod program {
    use super::*;
    use crate::engine::real::Real;

    const PARTS: &str = "parts of vehicles and objects";
    const DETAIL: usize = 0x3D4_3BD0;

    fn install(real: &Real, bounded: bool) -> Vec<(&'static str, bool)> {
        // SAFETY: a copy of the program, of which nothing runs.
        unsafe { put(real.base, bounded) }.unwrap()
    }

    fn change(real: &Real, at: usize) {
        real.put(at, real.get::<u8>(at) ^ 1);
    }

    /// Runs alone: where the program is, is one variable.
    #[test]
    #[ignore = "needs the game's program"]
    fn every_part_fits_and_one_that_differs_is_left_alone() {
        let real = Real::new();
        // The digests' ends, some calls, and the first bytes of what is replaced.
        let calls = [0x500_77B1, 0x3A_D8A4, 0x3A_D9A4, 0x21D_0444, 0x1D2_9081, 0xB4_3DDC, 0x54_7AEB, 0x3D7_70EB, 0x67_EC3B, 0xCA_3390, 0x103_2AF4, 0x3D6_CD18, 0x38D_8D24];
        let bytes = |real: &Real| calls.map(|at| real.get::<[u8; 5]>(at));
        let own = bytes(&real);
        let all = install(&real, true);
        println!("{}", says(&all));
        assert!(all.len() > 9 && all.iter().all(|part| part.1), "{all:?}");
        assert!(bytes(&real).iter().zip(&own).all(|(now, own)| now != own));
        assert_eq!(real.get::<u8>(DETAIL), 0xE9);
        drop(real);

        // Other code in one part.
        let real = Real::new();
        change(&real, 0x111_3400);
        let all = install(&real, true);
        assert_eq!(all.iter().filter(|part| !part.1).map(|part| part.0).collect::<Vec<_>>(), [PARTS]);
        assert_eq!((bytes(&real)[1], bytes(&real)[2]), (own[1], own[2]));
        drop(real);

        // One of the sound's clocks is another: all of the sound stays. The guard of the places is missing: so does the vehicles' detail.
        let real = Real::new();
        change(&real, 0x540_4D41);
        let first: [u8; 4] = real.get(0x21_9C01);
        let all = install(&real, false);
        assert_eq!(all.iter().filter(|part| !part.1).map(|part| part.0).collect::<Vec<_>>(), ["sound"]);
        assert_eq!(bytes(&real)[3..9], own[3..9]);
        assert_eq!((real.get::<[u8; 4]>(0x21_9C01), real.get::<u8>(DETAIL), bytes(&real)[12]), (first, 0x41, own[12]));
        drop(real);

        // Without the first part there is none.
        let real = Real::new();
        change(&real, 0x500_7770);
        assert!(install(&real, true).is_empty());
        assert!(bytes(&real) == own && real.get::<u8>(DETAIL) == 0x41);
    }

    #[test]
    #[ignore = "needs the game's program"]
    fn calls_are_changed_all_or_none() {
        let real = Real::new();
        BASE.store(real.base, Relaxed);
        let mine = levels as *const () as usize;
        let good = Call { at: 0x3A_D8A4, to: 0x3A_D8B0, with: mine };
        let own: [u8; 5] = real.get(good.at);
        // SAFETY: nothing of the program runs.
        unsafe {
            assert!(!place("test", &[good, Call { at: 0x3A_D9A4, to: 0x3A_D8B0, with: mine }]).unwrap());
            assert_eq!(real.get::<[u8; 5]>(0x3A_D8A4), own);
            assert!(known("test", &[Code(PED_DATA, 0x4DA_658B, "bc7112e28a700645c1f575a9e0a076650def43900f16fad7897e014ae489f2f2")]));
            assert!(!known("test", &[Code(PED_DATA, 0x4DA_658C, "bc7112e28a700645c1f575a9e0a076650def43900f16fad7897e014ae489f2f2")]));
        }
    }
}
