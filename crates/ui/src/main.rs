//! Cleandro desktop application entry point.
//!
//! Default build provides the full end-to-end CLI workflow (works on Rust 1.88+).
//! Build with `--features rune-ui` (Rust 1.99+) to launch the native GPU window powered by Rune.

#[cfg(not(feature = "rune-ui"))]
mod cli;
mod controller;
mod report;
#[cfg(feature = "rune-ui")]
mod rune_app;
mod state;
mod theme;

fn main() {
    #[cfg(feature = "rune-ui")]
    {
        rune_app::run();
    }

    #[cfg(not(feature = "rune-ui"))]
    {
        let args: Vec<String> = std::env::args().collect();
        cli::run_cli(&args);
    }
}
