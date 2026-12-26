//! `sdl_test!`: a test whose body runs on the one thread that owns SDL.
//!
//! SDL takes the thread that first initialises it for its main thread and
//! asserts on every later use from another, and GTK does the same. libtest
//! gives each test a thread of its own, so every test that opens a window
//! hands its body to one thread that lives as long as the test binary. The
//! unit tests and `tests/engine.rs` both compile this file.

use std::panic::AssertUnwindSafe;
use std::sync::mpsc::{self, Sender};
use std::sync::OnceLock;

type Job = Box<dyn FnOnce() + Send>;

fn jobs() -> &'static Sender<Job> {
    static JOBS: OnceLock<Sender<Job>> = OnceLock::new();
    JOBS.get_or_init(|| {
        let (jobs, queue) = mpsc::channel::<Job>();
        std::thread::Builder::new()
            .name("bones-sdl".to_string())
            // A debug-build egui frame plus wasmtime instantiation needs
            // more than the 2 MiB a spawned thread gets by default; libtest
            // gives its own test threads 8 MiB, so match that.
            .stack_size(8 * 1024 * 1024)
            .spawn(move || {
                for job in queue {
                    job();
                }
            })
            .expect("the SDL thread spawns");
        jobs
    })
}

/// Runs one test body on the SDL thread and waits for it.
///
/// A panic inside the body is caught and raised again here, on the calling
/// test's own thread, so an ordinary failed assertion is reported as that
/// test failing — rather than killing the shared thread and leaving every
/// later SDL test blocked on a channel nobody reads. It is raised with
/// `panic!` and its original message: `resume_unwind` skips the panic hook,
/// and libtest would then report the failure without saying what failed.
pub(crate) fn run(body: impl FnOnce() + Send + 'static) {
    let (done, wait) = mpsc::channel();
    jobs()
        .send(Box::new(move || {
            let outcome = std::panic::catch_unwind(AssertUnwindSafe(body));
            let _ = done.send(outcome);
        }))
        .expect("the SDL thread outlives every test");
    if let Err(panic) = wait.recv().expect("the SDL thread reports an outcome") {
        let message = panic
            .downcast_ref::<String>()
            .map(String::as_str)
            .or_else(|| panic.downcast_ref::<&str>().copied())
            .unwrap_or("the test body panicked with a non-string payload");
        panic!("{message}")
    }
}

/// Declares a test whose body must run on the SDL-owning thread — anything
/// that opens a window, pumps events, or drives a wry panel.
macro_rules! sdl_test {
    ($(#[$attr:meta])* fn $name:ident() $body:block) => {
        $(#[$attr])*
        #[test]
        fn $name() {
            $crate::sdl_test::run(move || $body)
        }
    };
}
