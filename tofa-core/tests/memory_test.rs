//! On its own, because an allocator serves the whole program.

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};
use tofa_core::memory::Erasing;

/// Stands for the system, and counts the blocks that come back with something in them.
struct Inspector;

static NOT_ERASED: AtomicUsize = AtomicUsize::new(0);

unsafe impl GlobalAlloc for Inspector {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        System.alloc(layout)
    }

    unsafe fn dealloc(&self, block: *mut u8, layout: Layout) {
        let content = std::slice::from_raw_parts(block, layout.size());
        if content.iter().any(|byte| *byte != 0) {
            NOT_ERASED.fetch_add(1, Ordering::Relaxed);
        }
        System.dealloc(block, layout);
    }
}

#[global_allocator]
static ALLOCATOR: Erasing<Inspector> = Erasing(Inspector);

#[test]
fn memory_is_erased_before_it_is_given_back() {
    let mut secret = "JBSWY3DP".to_string();
    secret.push_str("EHPK3PXP"); // Moves to a larger block.
    drop(secret);
    assert_eq!(NOT_ERASED.load(Ordering::Relaxed), 0);
}
