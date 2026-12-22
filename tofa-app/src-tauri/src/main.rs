// tofa-app/src-tauri/src/main.rs
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use tofa_core::memory::Erasing;

#[global_allocator]
static ALLOCATOR: Erasing = Erasing(std::alloc::System);

fn main() {
    tofa_app_lib::run();
}
