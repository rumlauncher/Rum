//! An explicit DLSS-G shutdown, including when a menu has already suspended interpolation.
//! As in Anachronic 1.0.2, a pause keeps resources. On user OFF also follow Streamline §6.4
//! and retire our copies only after the last lists and present have completed.
use std::sync::atomic::Ordering::{AcqRel, Acquire};
use std::sync::{Mutex, PoisonError};
use std::time::Instant;

use super::{BETWEEN, Maker, VIEW, abi, copies, maker};

enum Release {
    Idle,
    Requested,
    Stopping(Option<abi::SlFreeResources>),
    Waiting(Option<abi::SlFreeResources>, Instant, u64),
}

static RELEASE: Mutex<Release> = Mutex::new(Release::Idle);

/// Serialize a new user choice with the final release. A quick re-enable cancels it.
pub(super) fn select(count: u32) {
    let mut release = RELEASE.lock().unwrap_or_else(PoisonError::into_inner);
    let old = BETWEEN.swap(count, AcqRel);
    if old != count {
        *release = if count == 0 && maker() != Maker::Intel { Release::Requested } else { Release::Idle };
    }
}

/// On the present thread, even if the last frame had no tags or was already suspended.
pub(super) fn stop(set: abi::SlDlssgSetOptions, free: Option<abi::SlFreeResources>) -> bool {
    let mut release = RELEASE.lock().unwrap_or_else(PoisonError::into_inner);
    if !matches!(*release, Release::Requested) {
        return false;
    }
    // SAFETY: the interposer is loaded for the run, with this viewport. No retain flag on user OFF.
    let code = unsafe { set(&VIEW, &abi::DlssgOptions::new(abi::DLSSG_OFF)) };
    if code != abi::RESULT_OK && code != abi::RESULT_WARN_OUT_OF_VRAM {
        // Leave the request pending for another present.
        return false;
    }
    *release = Release::Stopping(free);
    true
}

/// Called only after a successful Present. The screen signals before Present, so wait for a later
/// signal on that same queue (D3D12's blocking present queue mode), and for all earlier engine lists.
pub(crate) fn finished(signal: u64, completed: impl FnOnce() -> u64) -> bool {
    if BETWEEN.load(Acquire) != 0 || !super::can_generate() || maker() == Maker::Intel {
        return false;
    }
    let mut release = RELEASE.lock().unwrap_or_else(PoisonError::into_inner);
    if !release.ready(signal, completed, crate::render::through) {
        return false;
    }
    let Release::Waiting(free, ..) = *release else { return false };
    if let Some(free) = free {
        // SAFETY: DLSS-G is off, tagging has stopped, all prior work is through and select is excluded.
        let code = unsafe { free(abi::FEATURE_DLSS_G, &VIEW) };
        if code != abi::RESULT_OK {
            tracing::warn!("Streamline: DLSS-G resource release returned {} ({code})", abi::result_name(code));
        }
    }
    // (Neural rendering works on the same copies.)
    if maker() == Maker::Skodar && !crate::render::neural::asked() {
        copies::clear();
    }
    *release = Release::Idle;
    true
}

impl Release {
    fn ready(&mut self, signal: u64, completed: impl FnOnce() -> u64, through: impl FnOnce(Instant) -> bool) -> bool {
        match *self {
            Release::Stopping(free) => {
                *self = Release::Waiting(free, Instant::now(), signal);
                false
            }
            Release::Waiting(_, when, last) => {
                let done = completed();
                done != u64::MAX && done > last && through(when)
            }
            _ => false,
        }
    }
}

/// No previous frame's inputs on a missed frame or while retrying a refused shutdown.
pub(super) fn untag(tag: abi::SlSetTagForFrame, token: *const abi::FrameToken, size: [u32; 2]) {
    let empty = [abi::BUFFER_DEPTH, abi::BUFFER_MOTION_VECTORS, abi::BUFFER_HUDLESS_COLOR, abi::BUFFER_UI_COLOR_AND_ALPHA]
        .map(|kind| abi::ResourceTag::new(std::ptr::null_mut(), kind, abi::VALID_UNTIL_PRESENT, abi::Extent::sized(size)));
    // SAFETY: the current frame token and four null tags, valid for this call.
    unsafe { tag(token, &VIEW, empty.as_ptr(), empty.len() as u32, std::ptr::null_mut()) };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_confirmed_stop_waits_for_the_present_and_prior_engine_lists() {
        let mut release = Release::Requested;
        assert!(!release.ready(5, || 6, |_| true));
        release = Release::Stopping(None);
        assert!(!release.ready(6, || 6, |_| true));
        assert!(!release.ready(7, || 6, |_| true));
        assert!(!release.ready(8, || 7, |_| false));
        assert!(!release.ready(9, || u64::MAX, |_| true));
        assert!(release.ready(10, || 8, |_| true));
        release = Release::Idle;
        assert!(!release.ready(11, || 9, |_| true));
    }
}
