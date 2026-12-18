//! The desktop agent: the real computer behind the library's [`Desktop`], its
//! command-line options, the global hotkey and the event loop.
#![expect(
    clippy::print_stdout,
    clippy::print_stderr,
    reason = "the binary owns the terminal: it says where it listens and why it stopped"
)]

use std::net::{IpAddr, SocketAddr, ToSocketAddrs};
use std::process::ExitCode;
use std::sync::Arc;

use global_hotkey::hotkey::{Code, HotKey, Modifiers};
use global_hotkey::{GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState};
use pasteport::{Desktop, Device};
use tao::event::Event;
use tao::event_loop::{ControlFlow, EventLoopBuilder};

const DEFAULT_PORT: u16 = 7777;
const USAGE: &str =
    "usage: pasteport --allow <device> [--allow ...] [--send-to <device>] [--port 7777]
  --allow    a tailnet device (name or address) that may send to this computer
  --send-to  the device that Ctrl+Alt+Cmd+V (Ctrl+Alt+Win+V) sends the clipboard to";

/// The real computer: its browser, clipboard and notifications.
struct ThisComputer;

impl Desktop for ThisComputer {
    fn open_url(&self, url: &str) -> Result<(), String> {
        open::that(url).map_err(|e| format!("could not open the link: {e}"))
    }

    fn copy_text(&self, text: &str) -> Result<(), String> {
        let mut clipboard =
            arboard::Clipboard::new().map_err(|e| format!("could not reach the clipboard: {e}"))?;
        let set = clipboard.set();
        // Ask clipboard managers and history not to keep it: it may be a password.
        #[cfg(target_os = "macos")]
        let set = arboard::SetExtApple::exclude_from_history(set);
        #[cfg(windows)]
        let set = arboard::SetExtWindows::exclude_from_history(set);
        set.text(text).map_err(|e| format!("could not copy: {e}"))
    }

    fn read_text(&self) -> Result<String, String> {
        let mut clipboard =
            arboard::Clipboard::new().map_err(|e| format!("could not reach the clipboard: {e}"))?;
        match clipboard.get_text() {
            Ok(text) => Ok(text),
            // An image or a file is on the clipboard, or nothing at all.
            Err(arboard::Error::ContentNotAvailable) => Ok(String::new()),
            Err(e) => Err(format!("could not read the clipboard: {e}")),
        }
    }

    fn notify(&self, message: &str) {
        let message = message.to_owned();
        // Showing a notification can block; never hold up the reply for it.
        std::thread::spawn(move || {
            if let Err(reason) = show_notification(&message) {
                eprintln!("pasteport: could not show a notification: {reason}");
            }
        });
    }
}

/// macOS only shows notifications from a signed app bundle, which a bare
/// binary is not, so the system's own script runner shows it instead. The
/// message is passed as an argument, never spliced into the script.
#[cfg(target_os = "macos")]
fn show_notification(message: &str) -> Result<(), String> {
    let status = std::process::Command::new("/usr/bin/osascript")
        .args(["-e", "on run argv"])
        .args([
            "-e",
            "display notification (item 1 of argv) with title \"Pasteport\"",
        ])
        .args(["-e", "end run", "--", message])
        .status()
        .map_err(|e| e.to_string())?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("osascript: {status}"))
    }
}

#[cfg(not(target_os = "macos"))]
fn show_notification(message: &str) -> Result<(), String> {
    notify_rust::Notification::new()
        .summary("pasteport")
        .body(message)
        .show()
        .map(|_| ())
        .map_err(|e| e.to_string())
}

struct Options {
    allowed_senders: Vec<IpAddr>,
    send_to: Option<Device>,
    port: u16,
}

fn parse_options(mut args: impl Iterator<Item = String>) -> Result<Options, String> {
    let mut options = Options {
        allowed_senders: Vec::new(),
        send_to: None,
        port: DEFAULT_PORT,
    };
    while let Some(flag) = args.next() {
        if !matches!(flag.as_str(), "--allow" | "--send-to" | "--port") {
            return Err(format!("unknown option: {flag}\n{USAGE}"));
        }
        let value = args
            .next()
            .ok_or_else(|| format!("{flag} needs a value\n{USAGE}"))?;
        match flag.as_str() {
            "--allow" => options.allowed_senders.extend(resolve_device(&value)?),
            "--send-to" => {
                // Devices listen on the default port; `--port` is this computer's own.
                let first = resolve_device(&value)?
                    .into_iter()
                    .next()
                    .ok_or_else(|| format!("\"{value}\" is not a device on the tailnet"))?;
                let address = SocketAddr::new(first, DEFAULT_PORT);
                options.send_to = Some(Device {
                    name: value,
                    address,
                });
            }
            _ => options.port = value.parse().map_err(|_| format!("bad port: {value}"))?,
        }
    }
    if options.allowed_senders.is_empty() {
        return Err(format!(
            "no device is allowed to send, so nothing could arrive\n{USAGE}"
        ));
    }
    Ok(options)
}

/// A device given as an address, or as a name the tailnet's DNS can resolve.
/// Never empty.
fn resolve_device(device: &str) -> Result<Vec<IpAddr>, String> {
    if let Ok(address) = device.parse() {
        return Ok(vec![address]);
    }
    // A name that resolves outside the tailnet is not the device that was meant.
    let addresses: Vec<IpAddr> = (device, 0)
        .to_socket_addrs()
        .map_err(|e| format!("could not find the device \"{device}\": {e}"))?
        .map(|a| a.ip())
        .filter(|ip| matches!(ip, IpAddr::V4(v4) if pasteport::in_tailscale_range(*v4)))
        .collect();
    if addresses.is_empty() {
        return Err(format!("\"{device}\" is not a device on the tailnet"));
    }
    Ok(addresses)
}

/// Receives what allowed devices send, until the server stops.
async fn receive(allowed_senders: Vec<IpAddr>, port: u16) -> Result<(), String> {
    let machine_addresses = if_addrs::get_if_addrs()
        .map_err(|e| format!("could not list network addresses: {e}"))?
        .into_iter()
        .map(|interface| interface.ip());
    let address = pasteport::tailscale_address(machine_addresses)
        .ok_or("this computer has no Tailscale address; is Tailscale connected?")?;

    let listen_on = SocketAddr::new(address.into(), port);
    let listener = tokio::net::TcpListener::bind(listen_on)
        .await
        .map_err(|e| format!("could not listen on {listen_on}: {e}"))?;

    println!("pasteport is listening on http://{listen_on}/send");
    for sender in &allowed_senders {
        println!("  allowed sender: {sender}");
    }

    let app = pasteport::app(Arc::new(ThisComputer), allowed_senders);
    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .await
    .map_err(|e| format!("the server stopped: {e}"))
}

/// Sends the clipboard to `device` whenever the hotkey is pressed. Never
/// returns: the operating system delivers hotkeys to the main thread's event
/// loop, which this becomes.
fn send_on_hotkey(device: Device) -> Result<(), String> {
    #[cfg_attr(
        not(target_os = "macos"),
        expect(
            unused_mut,
            reason = "only macOS configures the loop after building it"
        )
    )]
    let mut event_loop = EventLoopBuilder::<GlobalHotKeyEvent>::with_user_event().build();
    #[cfg(target_os = "macos")]
    {
        use tao::platform::macos::{ActivationPolicy, EventLoopExtMacOS};
        // No Dock icon: the agent has no windows.
        event_loop.set_activation_policy(ActivationPolicy::Accessory);
    }

    let hotkeys = GlobalHotKeyManager::new().map_err(|e| format!("hotkeys unavailable: {e}"))?;
    let send_clipboard = HotKey::new(
        Some(Modifiers::CONTROL | Modifiers::ALT | Modifiers::META),
        Code::KeyV,
    );
    hotkeys
        .register(send_clipboard)
        .map_err(|e| format!("could not claim the hotkey Ctrl+Alt+Cmd+V: {e}"))?;
    println!(
        "  Ctrl+Alt+Cmd+V sends the clipboard to {} ({})",
        device.name, device.address
    );

    let wake = event_loop.create_proxy();
    GlobalHotKeyEvent::set_event_handler(Some(move |event| {
        // The loop refuses events only once it has stopped, and then nobody is
        // left to send the clipboard anyway.
        wake.send_event(event).ok();
    }));

    event_loop.run(move |event, _, control_flow| {
        // Dropping the manager would release the hotkey.
        let _keep_claimed = &hotkeys;
        *control_flow = ControlFlow::Wait;
        if let Event::UserEvent(pressed) = event
            && pressed.state == HotKeyState::Pressed
        {
            let device = device.clone();
            // Sending waits on the network; the event loop must not.
            std::thread::spawn(move || pasteport::send_clipboard_to(&ThisComputer, &device));
        }
    })
}

fn run() -> Result<(), String> {
    let Options {
        allowed_senders,
        send_to,
        port,
    } = parse_options(std::env::args().skip(1))?;
    let runtime = tokio::runtime::Runtime::new().map_err(|e| format!("could not start: {e}"))?;

    match send_to {
        None => runtime.block_on(receive(allowed_senders, port)),
        Some(device) => {
            runtime.spawn(async move {
                if let Err(reason) = receive(allowed_senders, port).await {
                    eprintln!("pasteport: {reason}");
                    #[expect(
                        clippy::exit,
                        reason = "the event loop owns the main thread and never returns, \
                                  so a listener that cannot run has no other way to stop the agent"
                    )]
                    std::process::exit(1);
                }
            });
            send_on_hotkey(device)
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
