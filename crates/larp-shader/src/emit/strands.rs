//! Strands of hair no wider than one drawn pixel, and hair that is not blurred close by ([`with_narrow_hair`]).
//!
//! `VS_HairStrandGeometry` (`1df91ec81a678fd0`) draws a strand as a ribbon of two drawn pixels at least (a centimetre at most), and says how much of
//! that width the strand covers; the pixel program thins it out by an even pattern of dots. `PS_SingleDrawBlurLowMaskUpscale2x`
//! (`3c0e984537499224`) then blurs all hair behind the upscaler, for the dots of the title's own. What DLSS makes of such ribbons is soft, with small
//! regular waves in it, and the blur smears it once more. With the rule here
//!
//! * a strand is one pixel wide, and as much more of it is there; one that covers more stays as wide as it covers, so hair is as dense as before;
//! * hair is blurred by how large it is drawn: none of it down to [`FROM`] pixels to a metre, from there on wider, as far as [`WHOLE`], where the
//!   bell is [`WIDTH`] of a drawn pixel. Small locks are where the dots' lines are plainer than the strands.
//!
//! One without the other gains little. MochaMishu found this out and measured it (LarpSandwich Native, `strands` and `hair` in its `tools/pack`);
//! trustno1-coder wrote it in the console's own instructions, put in before the program is converted (Darner 9b25fa7a3, `emit/strands.rs`, from which
//! this is; both GPL-3.0-or-later). There the renderer says each frame how wide a strand is to be. Here the programs are made only for a run that
//! wants them narrow, so the width stands in them.

use std::cell::Cell;

use super::{Container, by_hash};
use crate::ShaderError;
use crate::native::{NativeProgram, StageIo};

const STRANDS: u64 = 0x1df9_1ec8_1a67_8fd0;
const BLUR: u64 = 0x3c0e_9845_3749_9224;

/// How large hair is drawn, in drawn pixels to a metre: down to the first it is not blurred, from the second on as wide as it gets.
const FROM: f32 = 420.0;
const WHOLE: f32 = 240.0;
const WIDTH: f32 = 0.5;

const LIT: u32 = 255;
const CLAMP: u32 = 1 << 15;
const HALF: u32 = 240;
const F1: u32 = 242;
const F_2: u32 = 245;
const fn v(n: u32) -> u32 {
    256 + n
}
const fn vop1(op: u32, to: u32, a: u32) -> u32 {
    0x7E00_0000 | to << 17 | op << 9 | a
}
/// `b` is a vector register's number.
const fn vop2(op: u32, to: u32, a: u32, b: u32) -> u32 {
    op << 25 | to << 17 | b << 9 | a
}
const fn vop3(op: u32, to: u32) -> u32 {
    0xD400_0000 | op << 16 | to
}
const fn of(a: u32, b: u32, c: u32) -> u32 {
    a | b << 9 | c << 18
}
const MOV: u32 = 0x01;
const BYTE_1: u32 = 0x12;
const RCP: u32 = 0x2A;
const CNDMASK: u32 = 1;
const SUB: u32 = 4;
const MUL: u32 = 8;
const MAX: u32 = 0x10;
const FMA: u32 = 0x14B;
/// The two-operand ones in the long form.
const LONG: u32 = 0x100;
const WAIT_FOR_CONSTANTS: u32 = 0xBF8C_C07F;

/// Words `put` in place of the program's own `has` at `at`.
struct Edit {
    at: usize,
    has: &'static [u32],
    put: Vec<u32>,
}

struct Rule {
    bytes: usize,
    edits: Vec<Edit>,
    /// Branches (`s_cbranch_execz`) past all of them, with their words.
    branches: &'static [(usize, u32)],
    /// What else the program has at the places where something is only put in.
    found: &'static [(usize, u32)],
    vgprs: u16,
}

/// v7: the width the strand covers; v8: the least there is; v11: the width it is drawn with. s42: where the byte is that tells how much more hair grows
/// behind it, v2 the size of a picture's half at a metre, both for v2 of the end (`more`). v24 to v27 and s44 are free.
fn strands() -> Rule {
    Rule {
        bytes: 1856,
        edits: vec![
            Edit {
                at: 0x568,
                has: &[0x2016_1107, 0x7E10_5508],
                put: vec![
                    0xF420_0B08, 0x5400_0000, WAIT_FOR_CONSTANTS, // s_buffer_load_dword s44, s[16:19], s42 (as the program does later)
                    vop1(BYTE_1, 25, 44),
                    vop2(MUL, 26, LIT, 2), 0x4034_B4B5,
                    vop3(FMA, 25), of(v(26), v(25), F1), // more
                    vop2(MUL, 26, HALF, 8), // one pixel of the least two
                    vop2(MAX, 11, v(7), 8), // the title's width
                    vop1(RCP, 8, v(8)),
                    vop3(LONG + MUL, 27) | CLAMP, of(v(7), v(8), 0),
                    vop3(LONG + MUL, 27) | CLAMP, of(v(25), v(27), 0),
                    vop2(MUL, 27, v(11), 27), // what it covers
                    vop2(MAX, 11, v(27), 26), // and the width for it
                    vop1(RCP, 26, v(11)),
                    vop3(LONG + MUL, 24) | CLAMP, of(v(27), v(26), 0), // the share of that
                ],
            },
            // How much of the strand is there, on its way out.
            Edit { at: 0x664, has: &[0xD507_8003, 0x0002_0702], put: vec![vop1(MOV, 3, v(24))] },
        ],
        branches: &[],
        found: &[],
        vgprs: 28,
    }
}

/// v5: first the drawn picture's height, then the blur's spread, squared, then how much of the blurred picture a pixel takes. v8: how many metres the
/// camera sees from its middle up, at the hair. v31 and v32 are free.
fn blur() -> Rule {
    Rule {
        bytes: 2496,
        edits: vec![
            Edit { at: 0x378, has: &[], put: vec![vop1(MOV, 31, v(5))] },
            Edit { at: 0x3d0, has: &[], put: vec![vop1(MOV, 32, v(8))] },
            Edit {
                at: 0x3f4,
                has: &[],
                put: vec![
                    vop2(MAX, 32, LIT, 32), 0.001f32.to_bits(),
                    vop1(RCP, 32, v(32)),
                    vop2(MUL, 31, HALF, 31),
                    vop2(MUL, 31, v(31), 32), // pixels to a metre
                    vop2(SUB, 31, LIT, 31), FROM.to_bits(),
                    vop3(LONG + MUL, 31) | CLAMP, of(LIT, v(31), 0), (1.0 / (FROM - WHOLE)).to_bits(), // the way from the one size to the other
                    vop3(FMA, 32), of(v(31), F_2, LIT), 3f32.to_bits(),
                    vop2(MUL, 32, v(31), 32),
                    vop2(MUL, 32, v(31), 32),
                    vop2(MUL, 32, LIT, 32), WIDTH.to_bits(),
                    vop2(MUL, 5, v(32), 32),
                ],
            },
            // Nothing of the blurred picture where it is not blurred: the program goes past the blur then. (v_cmp_lt_f32 vcc, 0, v31)
            Edit { at: 0x414, has: &[], put: vec![0x7C02_0000 | 31 << 9 | 128, vop2(CNDMASK, 5, 128, 5)] },
        ],
        branches: &[(0x0e0, 0xBF88_020E), (0x364, 0xBF88_016D)],
        found: &[(0x378, 0x0E0A_0AFF), (0x3d0, 0x2010_10FF), (0x3f4, 0x200A_0AFF), (0x414, 0x7C26_0AFF)],
        vgprs: 33,
    }
}

thread_local! {
    static ASKED: Cell<bool> = const { Cell::new(false) };
}

/// Translates with `f` on this thread, with the two programs of this module by the rule here, if `on`.
pub fn with_narrow_hair<R>(on: bool, f: impl FnOnce() -> R) -> R {
    struct Before(bool);
    impl Drop for Before {
        fn drop(&mut self) {
            ASKED.set(self.0);
        }
    }
    let _before = Before(ASKED.replace(on));
    f()
}

/// Puts the rule into `native` if it is asked for and `c` is one of the programs.
pub(super) fn apply(c: &Container, native: &mut NativeProgram) -> Result<(), ShaderError> {
    if !ASKED.get() {
        return Ok(());
    }
    let rule = match by_hash::hash(c) {
        STRANDS => strands(),
        BLUR => blur(),
        _ => return Ok(()),
    };
    if put_in(native, &rule) { Ok(()) } else { Err(ShaderError::Malformed("hair is not where the rule for it looks")) }
}

fn word(code: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(code.get(at..at + 4)?.try_into().ok()?))
}

fn put_in(native: &mut NativeProgram, rule: &Rule) -> bool {
    let code = &mut native.code;
    let known = code.len() == rule.bytes
        && rule.found.iter().chain(rule.branches).all(|&(at, is)| word(code, at) == Some(is))
        && rule.edits.iter().all(|e| e.has.iter().enumerate().all(|(i, &is)| word(code, e.at + 4 * i) == Some(is)));
    if !known {
        return false;
    }
    let more: isize = rule.edits.iter().map(|e| e.put.len() as isize - e.has.len() as isize).sum();
    for &(at, is) in rule.branches {
        code[at..at + 4].copy_from_slice(&is.wrapping_add_signed(more as i32).to_le_bytes());
    }
    // (From the last to the first: a place before is where it was.)
    for e in rule.edits.iter().rev() {
        code.splice(e.at..e.at + 4 * e.has.len(), e.put.iter().flat_map(|w| w.to_le_bytes()));
    }
    native.vgprs = native.vgprs.max(rule.vgprs);
    // The exports stand behind all of it.
    if let StageIo::Ps { patches, .. } = &mut native.io {
        patches.iter_mut().for_each(|p| p.offset = p.offset.wrapping_add_signed(more as i32));
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx10;
    use crate::native::{ExportPatch, HwStage};

    /// A program of the size with its words where the rule looks for them, and nothing else of it.
    fn program(rule: &Rule, stage: HwStage) -> NativeProgram {
        let mut code: Vec<u8> = std::iter::repeat_n(0xbf80_0000u32, rule.bytes / 4 - 1).chain([0xbf81_0000]).flat_map(u32::to_le_bytes).collect();
        let own = rule.edits.iter().flat_map(|e| e.has.iter().enumerate().map(|(i, &w)| (e.at + 4 * i, w)));
        for (at, word) in own.chain(rule.found.iter().chain(rule.branches).copied()) {
            code[at..at + 4].copy_from_slice(&word.to_le_bytes());
        }
        let patches = vec![ExportPatch { mrt: 0, offset: 0x930 / 4, code: vec![0] }];
        let io = match stage {
            HwStage::Ps => StageIo::Ps { inputs: Vec::new(), input_addr: 0, db_shader_control: 0, cb_shader_mask: 0xF, patches },
            _ => StageIo::Vs { inputs: Vec::new(), outputs: Vec::new() },
        };
        NativeProgram { stage, wave64: true, vgprs: 24, layout: Vec::new(), used: Vec::new(), io, code }
    }

    fn text(p: &NativeProgram, from: usize, many: usize) -> Vec<String> {
        let all = gfx10::decode(&p.code).unwrap();
        let first = all.iter().position(|i| i.offset == from).unwrap();
        all[first..first + many].iter().map(|i| i.text(true)).collect()
    }

    #[test]
    fn a_strands_width_and_share_are_reckoned_anew() {
        let mut p = program(&strands(), HwStage::Vs);
        assert!(put_in(&mut p, &strands()));
        assert_eq!(
            text(&p, 0x568, 15),
            [
                "s_buffer_load_dword s44, s[16:19], s42",
                "s_waitcnt lgkmcnt(0)",
                "v_cvt_f32_ubyte1 v25, s44",
                "v_mul_f32 v26, lit(0x4034b4b5), v2",
                "v_fma_f32 v25, v26, v25, 1.0",
                "v_mul_f32 v26, 0.5, v8",
                "v_max_f32 v11, v7, v8",
                "v_rcp_f32 v8, v8",
                "v_mul_f32 v27, v7, v8 clamp",
                "v_mul_f32 v27, v25, v27 clamp",
                "v_mul_f32 v27, v11, v27",
                "v_max_f32 v11, v27, v26",
                "v_rcp_f32 v26, v11",
                "v_mul_f32 v24, v27, v26 clamp",
                "s_nop 0x0000",
            ]
        );
        assert_eq!(p.vgprs, 28);
        assert!(!put_in(&mut p, &strands()), "once");
    }

    #[test]
    fn the_blurs_branches_and_exports_move_with_it() {
        let before = program(&blur(), HwStage::Ps);
        let mut p = before.clone();
        assert!(put_in(&mut p, &blur()));
        let more = (p.code.len() - before.code.len()) / 4;
        assert_eq!(text(&p, 0x378, 1), ["v_mov_b32 v31, v5"]);
        assert_eq!(text(&p, 0x3d4, 1), ["v_mov_b32 v32, v8"]);
        assert_eq!(
            text(&p, 0x3fc, 12),
            [
                "v_max_f32 v32, lit(0x3a83126f), v32",
                "v_rcp_f32 v32, v32",
                "v_mul_f32 v31, 0.5, v31",
                "v_mul_f32 v31, v31, v32",
                "v_sub_f32 v31, lit(0x43d20000), v31",
                "v_mul_f32 v31, lit(0x3bb60b61), v31 clamp",
                "v_fma_f32 v32, v31, -2.0, lit(0x40400000)",
                "v_mul_f32 v32, v31, v32",
                "v_mul_f32 v32, v31, v32",
                "v_mul_f32 v32, lit(0x3f000000), v32",
                "v_mul_f32 v5, v32, v32",
                // (the program's own first word behind it)
                &text(&before, 0x3f4, 1)[0],
            ]
        );
        assert_eq!(word(&p.code, 0x0e0), Some(0xBF88_020E + more as u32));
        assert_eq!(word(&p.code, 0x364), Some(0xBF88_016D + more as u32));
        let StageIo::Ps { patches, .. } = &p.io else { unreachable!() };
        assert_eq!(patches[0].offset as usize, 0x930 / 4 + more);
    }

    #[test]
    fn it_is_asked_for_and_only_as_long() {
        assert!(!ASKED.get());
        assert!(with_narrow_hair(true, || ASKED.get()));
        assert!(!ASKED.get());
    }
}
