//! What becomes of the memory that a program no longer needs.

use std::alloc::{GlobalAlloc, Layout, System};
use std::mem::MaybeUninit;
use zeroize::Zeroize;

/// An allocator that erases the memory it is given back.
///
/// Erasing the passphrase and the secrets where they are kept is not enough: a string
/// that grows, a parser or a library leave copies of them behind, out of our reach.
///
/// ```
/// use tofa_core::memory::Erasing;
///
/// #[global_allocator]
/// static ALLOCATOR: Erasing = Erasing(std::alloc::System);
/// ```
pub struct Erasing<A = System>(pub A);

// SAFETY: every block comes from the allocator inside, and goes back to it as it came.
unsafe impl<A: GlobalAlloc> GlobalAlloc for Erasing<A> {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        self.0.alloc(layout)
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        self.0.alloc_zeroed(layout)
    }

    // `realloc` is left as it is: it moves the content to a new block, then comes here.
    unsafe fn dealloc(&self, block: *mut u8, layout: Layout) {
        let content = block.cast::<MaybeUninit<u8>>();
        std::slice::from_raw_parts_mut(content, layout.size()).zeroize();
        self.0.dealloc(block, layout);
    }
}
