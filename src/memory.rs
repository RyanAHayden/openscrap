//! Giving back the memory of large photos without holding up the window.
//!
//! Linux takes back a large block at once, and until that is done no thread of the program can be given
//! memory, nor can the graphics card's driver: for a photo of 6000 x 4000 that is 10 to 40 ms, in
//! which the window stands still. So the pages of a large block are handed back first, a few at a time,
//! in a way that lets the others go on. See `research/performance.md`.

use std::alloc::{GlobalAlloc, Layout, System};

/// The pages of blocks from this size on are handed back first.
#[cfg(any(target_os = "linux", test))]
const LARGE: usize = 1 << 20;

/// The system's memory, with the pages of large blocks handed back before the blocks.
pub struct InParts;

// SAFETY: all is done by `System`, with the layouts it is given.
unsafe impl GlobalAlloc for InParts {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        unsafe { System.alloc(layout) }
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        unsafe { System.alloc_zeroed(layout) }
    }

    unsafe fn realloc(&self, block: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        unsafe { System.realloc(block, layout, size) }
    }

    unsafe fn dealloc(&self, block: *mut u8, layout: Layout) {
        #[cfg(target_os = "linux")]
        if layout.size() >= LARGE {
            // SAFETY: the block is given back, so nobody needs what is in it any more.
            unsafe { empty(block, layout.size()) };
        }
        unsafe { System.dealloc(block, layout) }
    }
}

/// Hand back the pages that are all inside this block. It stays a block, with other bytes in it.
///
/// # Safety
/// The block is as large as this, and what is in it is not needed any more.
#[cfg(target_os = "linux")]
unsafe fn empty(block: *mut u8, size: usize) {
    use rustix::mm::{Advice, madvise};
    /// How much at once: well under a millisecond.
    const PART: usize = 2 << 20;
    /// Pages are no larger than this on any machine; its multiples are where a page begins.
    const PAGE: usize = 64 << 10;
    let mut at = block.align_offset(PAGE);
    while at + PAGE <= size {
        let part = (size - at).min(PART) / PAGE * PAGE;
        // SAFETY: whole pages of the block. When it fails they are given back with the block.
        let _ = unsafe { madvise(block.add(at).cast(), part, Advice::LinuxDontNeed) };
        at += part;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_large_block_keeps_what_is_in_it_until_it_is_given_back() {
        for (size, align) in [(LARGE - 1, 1), (LARGE, 1), (LARGE * 3 + 7, 4), (LARGE + 5, 64)] {
            let layout = Layout::from_size_align(size, align).unwrap();
            // SAFETY: the block is as large as the layout says, and used only until it is given back.
            unsafe {
                let block = InParts.alloc_zeroed(layout);
                assert!(!block.is_null() && block.align_offset(align) == 0);
                assert_eq!((*block, *block.add(size - 1)), (0, 0));
                *block.add(size - 1) = 7;
                assert_eq!(*block.add(size - 1), 7);
                #[cfg(target_os = "linux")]
                if size >= LARGE {
                    let middle = block.add(size / 2);
                    *middle = 7;
                    empty(block, size);
                    assert_eq!(*middle, 0, "its pages were not handed back");
                }
                InParts.dealloc(block, layout);
            }
        }
    }
}
