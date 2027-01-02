//! What the game costs the PC: how busy its processor and its graphics card are, and the memory of both.
use std::collections::HashMap;
use std::time::{Duration, Instant};

use windows::Win32::System::ProcessStatus::{K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS, PROCESS_MEMORY_COUNTERS_EX};
use windows_sys::Win32::Foundation::FILETIME;
use windows_sys::Wdk::System::SystemInformation::{NtQuerySystemInformation, SystemProcessorPerformanceInformation};
use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
use windows_sys::Win32::System::Threading::{GetCurrentProcess, GetProcessTimes, GetSystemTimes};

use super::figures::{Advice, Figures};
use crate::render;

/// Time on all processors together, in tenths of microseconds: with this program, with nothing, and all there was.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) struct Spent {
    pub(crate) game: u64,
    pub(crate) idle: u64,
    pub(crate) all: u64,
}

impl Spent {
    pub(crate) fn now() -> Option<Spent> {
        let time = |t: FILETIME| u64::from(t.dwHighDateTime) << 32 | u64::from(t.dwLowDateTime);
        let mut t = [FILETIME { dwLowDateTime: 0, dwHighDateTime: 0 }; 7];
        let [born, gone, kernel, user, idle, all_kernel, all_user] = &mut t;
        // SAFETY: plain questions about this process and the system, with room for the answers.
        let known = unsafe { GetProcessTimes(GetCurrentProcess(), born, gone, kernel, user) != 0 && GetSystemTimes(idle, all_kernel, all_user) != 0 };
        // (The kernel's time has the idle time in it.)
        known.then(|| Spent { game: time(t[2]) + time(t[3]), idle: time(t[4]), all: time(t[5]) + time(t[6]) })
    }

    /// How busy the processor was since `before`, in percent: with the game, with everything.
    fn since(self, before: Spent) -> Option<[f32; 2]> {
        let all = self.all.checked_sub(before.all).filter(|&all| all > 0)? as f32;
        let part = |n: u64| (100.0 * n as f32 / all).clamp(0.0, 100.0);
        Some([part(self.game.saturating_sub(before.game)), 100.0 - part(self.idle.saturating_sub(before.idle))])
    }
}

/// What was last asked for, and what came of it.
#[derive(Default)]
pub(super) struct Load {
    spent: Option<(Instant, Spent)>,
    processor: Option<[f32; 2]>,
    /// What each of the processor's threads had done, and how busy it was since.
    each: Vec<[i64; 2]>,
    cores: Vec<f32>,
    /// The time each thread had taken, and how busy the busiest was since.
    threads: HashMap<u32, Duration>,
    busiest: Option<f32>,
    /// Bytes copied by then, and how many there are a second.
    copied: Option<u64>,
    copies: Option<f32>,
    /// What the player was told, and since when: it stands for a moment.
    advice: Option<(Instant, Advice)>,
}

impl Load {
    /// Shorter than this the counts of time say little.
    const OVER: Duration = Duration::from_millis(900);
    /// How long an advice stands at least.
    const STANDS: Duration = Duration::from_secs(2);

    /// Puts it all into the figures. (`all`: also what takes a while to ask for.)
    pub(super) fn fill(&mut self, figures: &mut Figures, now: Instant, all: bool) {
        let has = render::has();
        match self.spent {
            Some((since, before)) if now.saturating_duration_since(since) >= Self::OVER => {
                let over = now.saturating_duration_since(since).as_secs_f32();
                if let Some(spent) = Spent::now() {
                    self.processor = spent.since(before);
                    self.spent = Some((now, spent));
                }
                let each = if all { each_done() } else { Vec::new() };
                self.cores = if each.len() == self.each.len() { each.iter().zip(&self.each).map(|(&now, &before)| busy(now, before)).collect() } else { Vec::new() };
                self.each = each;
                self.busiest = if all { self.busiest(over) } else { None };
                let copied = has.map(|has| has.copied);
                self.copies = copied.zip(self.copied).map(|(now, before)| now.saturating_sub(before) as f32 / over);
                self.copied = copied;
            }
            None => self.spent = Spent::now().map(|spent| (now, spent)),
            _ => {}
        }
        figures.processor = self.processor;
        figures.memory = memory();
        figures.card = render::card_busy();
        figures.warm = render::card_warm();
        figures.card_memory = render::card_memory_used();
        figures.waiting = render::pipelines_waiting();
        figures.busiest = self.busiest;
        figures.cores = self.cores.clone();
        figures.names = [render::card_name().map(short), processor_name()];
        figures.card_has = render::card_memory_all();
        figures.beside = render::card_memory_beside();
        figures.kinds = has.map(|has| has.kinds);
        figures.made = has.map(|has| has.made);
        figures.copied = self.copies.zip(figures.frame).map(|(bytes, ms)| bytes * ms / 1000.0);
        let advice = figures.limit();
        if self.advice.is_none_or(|(since, told)| told != advice && now.saturating_duration_since(since) >= Self::STANDS) {
            self.advice = Some((now, advice));
        }
        figures.advice = self.advice.map(|(_, told)| told);
    }

    /// How busy the busiest thread was in the seconds since this was last asked, in percent.
    fn busiest(&mut self, over: f32) -> Option<f32> {
        let threads: HashMap<_, _> = larp_loader::Thread::others().iter().filter_map(|t| Some((t.id(), render::time_of(t.id())?))).collect();
        let took = threads.iter().filter_map(|(id, now)| Some(now.saturating_sub(*self.threads.get(id)?)));
        let most = took.max().map(|most| (100.0 * most.as_secs_f32() / over).min(100.0));
        self.threads = threads;
        most
    }
}

/// Time with nothing to do and all time, of each of the processor's threads (up to 64).
fn each_done() -> Vec<[i64; 2]> {
    // SYSTEM_PROCESSOR_PERFORMANCE_INFORMATION: idle, kernel (with the idle time in it), user, two more, and a count.
    let mut of = [[0i64; 6]; 64];
    let mut wrote = 0;
    // SAFETY: a question about the system, with room for the answer and how large it is.
    let code = unsafe { NtQuerySystemInformation(SystemProcessorPerformanceInformation, of.as_mut_ptr().cast(), size_of_val(&of) as u32, &mut wrote) };
    let many = if code < 0 { 0 } else { wrote as usize / size_of::<[i64; 6]>() };
    of.iter().take(many).map(|t| [t[0], t[1] + t[2]]).collect()
}

/// How busy one was between the two, from 0 to 1.
fn busy([idle, all]: [i64; 2], before: [i64; 2]) -> f32 {
    let all = all - before[1];
    if all <= 0 { 0.0 } else { (1.0 - (idle - before[0]) as f32 / all as f32).clamp(0.0, 1.0) }
}

/// A name without what every one has.
fn short(name: &str) -> String {
    let name = name.split(" with ").next().unwrap_or(name);
    let name = ["NVIDIA ", "(R)", "(TM)", "(tm)", "AMD ", "Intel ", " CPU", " Processor", "Laptop GPU"].iter().fold(name.to_owned(), |name, what| name.replace(what, ""));
    let words: Vec<_> = name.split_whitespace().filter(|word| !word.ends_with("-Core")).collect();
    words.join(" ")
}

/// What the processor calls itself.
fn processor_name() -> Option<String> {
    use std::arch::x86_64::__cpuid;
    static NAME: std::sync::OnceLock<Option<String>> = std::sync::OnceLock::new();
    let asks = || {
        let words = (__cpuid(0x8000_0000).eax >= 0x8000_0004).then(|| [2, 3, 4].map(|n| __cpuid(0x8000_0000 + n)))?;
        let bytes: Vec<u8> = words.iter().flat_map(|w| [w.eax, w.ebx, w.ecx, w.edx]).flat_map(u32::to_le_bytes).take_while(|&b| b != 0).collect();
        Some(short(&String::from_utf8_lossy(&bytes))).filter(|name| !name.is_empty())
    };
    NAME.get_or_init(asks).clone()
}

/// The game's memory (what is its alone, in the PC's memory or put away), what is free, and all there is.
fn memory() -> Option<[u64; 3]> {
    let mut game = PROCESS_MEMORY_COUNTERS_EX { cb: size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32, ..Default::default() };
    // SAFETY: questions about this process and the system; both structures say how large they are.
    unsafe {
        let own = windows::Win32::Foundation::HANDLE(GetCurrentProcess());
        if !K32GetProcessMemoryInfo(own, (&raw mut game).cast::<PROCESS_MEMORY_COUNTERS>(), game.cb).as_bool() {
            return None;
        }
        let mut all: MEMORYSTATUSEX = std::mem::zeroed();
        all.dwLength = size_of::<MEMORYSTATUSEX>() as u32;
        (GlobalMemoryStatusEx(&mut all) != 0).then_some([game.PrivateUsage as u64, all.ullAvailPhys, all.ullTotalPhys])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_processor_is_busy_with_what_is_not_idle() {
        let before = Spent { game: 100, idle: 1000, all: 5000 };
        let now = Spent { game: 1100, idle: 3500, all: 10_000 };
        assert_eq!(now.since(before), Some([20.0, 50.0]));
        assert_eq!(before.since(before), None);
        // (Idle time is counted by itself, and may be a little more than all.)
        assert_eq!(Spent { game: 100, idle: 7000, all: 10_000 }.since(before), Some([0.0, 0.0]));
    }

    #[test]
    fn each_thread_of_the_processor_has_its_own_load_and_names_are_short() {
        assert_eq!([busy([150, 300], [100, 100]), busy([100, 100], [100, 100]), busy([500, 300], [100, 100])], [0.75, 0.0, 0.0]);
        let all = each_done();
        assert!(!all.is_empty() && all.iter().all(|&[idle, all]| idle >= 0 && all > 0), "{all:?}");
        assert!(processor_name().is_some());
        let names = ["NVIDIA GeForce RTX 5060", "AMD Ryzen 7 9700X 8-Core Processor", "AMD Ryzen 5 5600G with Radeon Graphics", "Intel(R) Core(TM) i5-12400F", "AMD Radeon RX 7900 XTX"];
        assert_eq!(names.map(short), ["GeForce RTX 5060", "Ryzen 7 9700X", "Ryzen 5 5600G", "Core i5-12400F", "Radeon RX 7900 XTX"]);
    }

    #[test]
    fn this_program_has_memory_and_takes_time() {
        let [game, free, all] = memory().unwrap();
        assert!(game > 1 << 20 && free > 1 << 20 && all > free, "{game} {free} {all}");
        let (mut load, mut figures, t) = (Load::default(), Figures::default(), Instant::now());
        load.fill(&mut figures, t, true);
        assert_eq!((figures.processor, figures.advice.is_some()), (None, true));
        let before = Spent::now().unwrap();
        while Spent::now().unwrap() == before {
            std::hint::spin_loop();
        }
        load.fill(&mut figures, t + Duration::from_secs(1), true);
        load.fill(&mut figures, t + Duration::from_secs(2), true);
        assert!((0.0..=100.0).contains(&figures.busiest.unwrap()), "{:?}", figures.busiest);
        let [game, all] = figures.processor.unwrap();
        assert!((0.0..=100.0).contains(&game) && (0.0..=100.0).contains(&all), "{game} {all}");
    }
}
