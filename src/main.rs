#![expect(
    clippy::print_stderr,
    reason = "the binary owns the terminal: it says why it stopped"
)]

use std::process::ExitCode;

use pasteport::Options;

mod adapters;

fn main() -> ExitCode {
    match Options::parse(std::env::args().skip(1)).and_then(adapters::event_loop::run) {
        Ok(()) => ExitCode::SUCCESS,
        Err(reason) => {
            eprintln!("pasteport: {reason}");
            ExitCode::FAILURE
        }
    }
}
