//! FORMA in a worker of Wish's page (docs/wish-engine.md): the engine contract over messages
//! instead of a socket. No window, no GPU and no plugins; pictures come from the CPU rasterizer.
//!
//! The page sends `{run, last}` once: the folder for checkpoints, and the file that always holds the
//! design as it is, if the page wants one. Then it sends one message for each request:
//! `{request, files}`, the request as JSON text and the files it reads, as
//! `[path, bytes]`. The reply is `{answer, events, files}`, with the files the request wrote. The
//! page keeps them: a worker has no disk, and what it holds is gone when it ends.

#[cfg(target_arch = "wasm32")]
mod worker;

fn main() {
    #[cfg(target_arch = "wasm32")]
    worker::start();
    #[cfg(not(target_arch = "wasm32"))]
    forma_engine::note!("forma-wish runs in a web page's worker; on a computer, Wish Pro starts `forma wish`");
}
