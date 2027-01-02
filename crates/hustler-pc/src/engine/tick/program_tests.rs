//! With `HUSTLER_TEST_PROGRAM=<its exe>` and `--include-ignored`, lay out the game's program as Windows would and apply the engine changes
//! in startup order. Each must find the bytes it expects and leave the others in place. None of the game's code runs.
use windows_sys::Win32::System::Memory::{MEM_COMMIT, MEM_RESERVE, PAGE_EXECUTE_READWRITE, VirtualAlloc};

/// A program laid out in memory, for good (what is put into it stays reachable).
pub(crate) struct Laid {
    pub(in crate::engine) info: larp_pe::ImageInfo,
    pub base: usize,
}

pub(crate) fn lay_out() -> Laid {
    let file = std::fs::read(std::env::var_os("HUSTLER_TEST_PROGRAM").expect("HUSTLER_TEST_PROGRAM")).unwrap();
    assert_eq!(blake3::hash(&file).to_hex().as_str(), crate::title::BUILD, "another build of the game");
    laid_out(&file)
}

pub(super) fn laid_out(file: &[u8]) -> Laid {
    let info = larp_pe::ImageInfo::parse(file).unwrap();
    let bytes = info.size_of_image as usize;
    // SAFETY: memory of the test's own, as large as the program says.
    let base = unsafe { VirtualAlloc(std::ptr::null(), bytes, MEM_RESERVE | MEM_COMMIT, PAGE_EXECUTE_READWRITE) } as usize;
    assert_ne!(base, 0);
    // SAFETY: the headers lie in front of the first section.
    unsafe { std::ptr::copy_nonoverlapping(file.as_ptr(), base as *mut u8, 0x400.min(file.len())) };
    for section in &info.sections {
        let n = section.file_size.min(section.virtual_size) as usize;
        let from = &file[section.file_offset as usize..][..n];
        // SAFETY: the section lies in the program.
        unsafe { std::ptr::copy_nonoverlapping(from.as_ptr(), (base + section.rva as usize) as *mut u8, n) };
    }
    relocate(file, &info, base);
    Laid { info, base }
}

/// The program's own addresses, for where it lies now.
fn relocate(file: &[u8], info: &larp_pe::ImageInfo, base: usize) {
    const PREFERRED: u64 = 0x1_4000_0000;
    let table = info.sections.iter().find(|s| s.name.starts_with(".reloc")).expect("it can be moved");
    let blocks = &file[table.file_offset as usize..][..table.file_size.min(table.virtual_size) as usize];
    let u32_at = |at: usize| u32::from_le_bytes(blocks[at..at + 4].try_into().unwrap());
    let mut at = 0;
    while at + 8 <= blocks.len() && u32_at(at + 4) >= 8 {
        let (page, bytes) = (u32_at(at) as usize, u32_at(at + 4) as usize);
        for entry in blocks[at + 8..at + bytes].chunks_exact(2).map(|e| u16::from_le_bytes([e[0], e[1]])) {
            if entry >> 12 == 10 {
                let place = (base + page + usize::from(entry & 0xFFF)) as *mut u64;
                // SAFETY: the table names places in the program.
                unsafe { place.write_unaligned(place.read_unaligned() - PREFERRED + base as u64) };
            }
        }
        at += bytes;
    }
}

