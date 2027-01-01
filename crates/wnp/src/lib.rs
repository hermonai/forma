//! FORMA as an engine of Wish Pro.
//!
//! Wish Pro drives each of its engines through one small contract, WNP/1 (docs/wish-engine.md):
//! a catalog of what can be called, the design's state by path, pictures and a camera, the
//! everyday controls, measurements, and an event whenever the design changes. This crate answers
//! that contract straight from the command registry, in the process that holds the design.
//!
//! [`Engine`] is the whole engine and knows no transport: it takes an op and its arguments and
//! gives back a value, so it runs the same in a program and in a web page. [`serve`] puts it on a
//! Unix socket, as `forma wish` does.
//!
//! Nothing here models anything. Every change is a FORMA command, each request is one undo step,
//! and a request that fails leaves the design as it was.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]
#![forbid(unsafe_code)]

mod args;
mod class;
mod controls;
mod engine;
mod frame;
mod paths;
mod proof;
#[cfg(unix)]
mod server;
#[cfg(test)]
mod tests;
mod view;

pub use class::Class;
pub use engine::Engine;
pub use engine::Failure;
pub use engine::Reply;
pub use engine::answer;
pub use frame::MAX_FRAME;
#[cfg(unix)]
pub use server::TOKEN_ENV;
#[cfg(unix)]
pub use server::serve;
