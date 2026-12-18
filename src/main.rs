#![expect(
    clippy::print_stdout,
    clippy::print_stderr,
    reason = "the binary owns the terminal: it says where it listens and why it stopped"
)]

use std::process::ExitCode;

use pasteport::Options;

mod adapters;
use adapters::{hotkey, network};

fn run() -> Result<(), String> {
    let Options {
        allowed_senders,
        send_to,
        port,
    } = Options::parse(std::env::args().skip(1), network::look_up)?;
    let runtime = tokio::runtime::Runtime::new().map_err(|e| format!("could not start: {e}"))?;

    match send_to {
        None => runtime.block_on(network::receive(allowed_senders, port)),
        Some(device) => {
            runtime.spawn(async move {
                if let Err(reason) = network::receive(allowed_senders, port).await {
                    eprintln!("pasteport: {reason}");
                    #[expect(
                        clippy::exit,
                        reason = "the event loop owns the main thread and never returns, \
                                  so a listener that cannot run has no other way to stop the agent"
                    )]
                    std::process::exit(1);
                }
            });
            hotkey::send_on_hotkey(device)
        }
    }
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(reason) => {
            eprintln!("pasteport: {reason}");
            ExitCode::FAILURE
        }
    }
}
