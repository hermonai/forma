//! The `forma` program: the desktop app in [`forma_studio::run`].
//!
//! Kept to this one call so a binary built outside this tree can run the same app with a kernel of
//! its own registered first (`forma_studio::register_kernel`).

#![cfg_attr(all(target_os = "windows", not(debug_assertions)), windows_subsystem = "windows")]

fn main() -> eframe::Result {
    forma_studio::run()
}
