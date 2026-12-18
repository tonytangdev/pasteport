//! The event loop everything runs under.

use global_hotkey::{GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState};
use pasteport::{Device, Options, Ready};
use tao::event::{Event, StartCause};
use tao::event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy};

use super::this_computer::ThisComputer;
use super::tray::{Choice, Tray};
use super::{hotkey, network};

enum News {
    Waiting(String),
    Ready(Box<Ready>),
    Stopped(String),
    Chosen(Choice),
    HotkeyPressed,
}

/// Never returns once it runs: the operating system delivers menus and hotkeys
/// to the main thread's event loop, which this becomes.
pub(crate) fn run(options: Options) -> Result<(), String> {
    #[cfg_attr(
        not(target_os = "macos"),
        expect(
            unused_mut,
            reason = "only macOS configures the loop after building it"
        )
    )]
    let mut event_loop = EventLoopBuilder::<News>::with_user_event().build();
    #[cfg(target_os = "macos")]
    {
        use tao::platform::macos::{ActivationPolicy, EventLoopExtMacOS};
        // No Dock icon: the agent has no windows.
        event_loop.set_activation_policy(ActivationPolicy::Accessory);
    }
    let runtime = tokio::runtime::Runtime::new().map_err(|e| format!("could not start: {e}"))?;
    runtime.spawn(work(options, event_loop.create_proxy()));
    let tell = event_loop.create_proxy();
    listen_for_the_hotkey(event_loop.create_proxy());

    let mut agent: Option<Agent> = None;
    event_loop.run(move |event, _, control_flow| {
        // Dropping the runtime would stop the agent.
        let _keep_working = &runtime;
        *control_flow = ControlFlow::Wait;
        match event {
            // macOS shows no icon made before its event loop runs.
            Event::NewEvents(StartCause::Init) => {
                let tell = tell.clone();
                match Tray::new(move |choice| {
                    tell.send_event(News::Chosen(choice)).ok();
                }) {
                    Ok(tray) => agent = Some(Agent::new(tray)),
                    Err(reason) => {
                        eprintln!("pasteport: could not show the icon: {reason}");
                        *control_flow = ControlFlow::ExitWithCode(1);
                    }
                }
            }
            Event::UserEvent(news) => {
                if let Some(agent) = &mut agent {
                    *control_flow = agent.hear(news);
                }
            }
            _ => {}
        }
    })
}

async fn work(options: Options, tell: EventLoopProxy<News>) {
    // Telling fails only once the event loop has stopped, and the agent with it.
    let ready = network::get_ready(&options, |missing| {
        tell.send_event(News::Waiting(missing)).ok();
    })
    .await;
    tell.send_event(News::Ready(Box::new(ready.clone()))).ok();
    if let Err(reason) = network::receive(ready).await {
        tell.send_event(News::Stopped(reason)).ok();
    }
}

fn listen_for_the_hotkey(tell: EventLoopProxy<News>) {
    GlobalHotKeyEvent::set_event_handler(Some(move |event: GlobalHotKeyEvent| {
        if event.state == HotKeyState::Pressed {
            tell.send_event(News::HotkeyPressed).ok();
        }
    }));
}

struct Agent {
    tray: Tray,
    /// The manager is kept because dropping it would release the hotkey.
    sends_to: Option<(Device, GlobalHotKeyManager)>,
}

impl Agent {
    const fn new(tray: Tray) -> Self {
        Self {
            tray,
            sends_to: None,
        }
    }

    fn hear(&mut self, news: News) -> ControlFlow {
        match news {
            News::Waiting(missing) => self.tray.show_status(&missing),
            News::Ready(ready) => {
                self.tray.show_status(&ready.status());
                if let Some(device) = ready.send_to {
                    self.claim_hotkey_for(device);
                }
            }
            News::Stopped(reason) => self.tray.show_status(&format!("Not receiving: {reason}")),
            News::HotkeyPressed => self.send_clipboard(),
            News::Chosen(Choice::LaunchAtLogin) => self.tray.switch_launch_at_login(),
            News::Chosen(Choice::Quit) => return ControlFlow::Exit,
        }
        ControlFlow::Wait
    }

    fn claim_hotkey_for(&mut self, device: Device) {
        match hotkey::claim() {
            Ok(claimed) => {
                self.tray
                    .show_hotkey(&format!("{} sends to {}", hotkey::NAME, device.name));
                self.sends_to = Some((device, claimed));
            }
            Err(reason) => self
                .tray
                .show_hotkey(&format!("{} is not available: {reason}", hotkey::NAME)),
        }
    }

    fn send_clipboard(&self) {
        if let Some((device, _)) = &self.sends_to {
            let device = device.clone();
            // Sending waits on the network; the event loop must not.
            std::thread::spawn(move || pasteport::send_clipboard_to(&ThisComputer, &device));
        }
    }
}
