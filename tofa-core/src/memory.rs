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

/// Three times what argon2, the greediest, takes on the stack.
const STACK: usize = 32 * 1024;

/// Do some `work`, then erase the part of the stack that it used.
///
/// A key leaves copies there on its way from one function to the next. They stay until
/// other calls write over them, which may never happen on a thread that waits.
pub(crate) fn leaving_no_trace<T>(work: impl FnOnce() -> T) -> T {
    let result = apart(work);
    erase_stack();
    result
}

/// Never inlined: its stack then starts where the one of `erase_stack` does.
#[inline(never)]
fn apart<T>(work: impl FnOnce() -> T) -> T {
    work()
}

#[inline(never)]
fn erase_stack() {
    [0_u64; STACK / 8].zeroize();
}
