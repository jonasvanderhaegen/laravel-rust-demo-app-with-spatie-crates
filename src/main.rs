use std::process::ExitCode;

// mimalloc handles a server's many small, short-lived allocations across threads faster than the system allocator...
#[cfg(not(feature = "debugbar"))]
#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

// Counts each request's allocations for the debugbar, with mimalloc still underneath...
#[cfg(feature = "debugbar")]
#[global_allocator]
static GLOBAL: debugbar::Allocator<mimalloc::MiMalloc> = debugbar::Allocator::new(mimalloc::MiMalloc);

fn main() -> ExitCode {
    app::configure().run()
}
