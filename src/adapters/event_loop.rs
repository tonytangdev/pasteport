//! The event loop everything runs under.

use std::time::{Duration, Instant};

use global_hotkey::{GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState};
use phonepaste::Options;
use tao::event::{Event, StartCause};
use tao::event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy};

use super::agent::{Agent, receive_from_scripts};
use super::tray::{Choice, Tray, View};
use super::{hotkey, network};

/// How soon the menu shows that a phone has paired.
const WHILE_PAIRING: Duration = Duration::from_secs(1);

enum News {
    AboutScripts(String),
    NotReceiving(String),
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
    let agent = Agent::new().map_err(|e| format!("could not read what was saved: {e}"))?;
    let runtime = tokio::runtime::Runtime::new().map_err(|e| format!("could not start: {e}"))?;
    let tell = event_loop.create_proxy();
    start(&agent, options, &runtime, &tell);

    let mut shown: Option<Shown> = None;
    let mut agent = Some(agent);
    event_loop.run(move |event, _, control_flow| {
        // Dropping the runtime would stop the agent.
        let _keep_working = &runtime;
        match event {
            // macOS shows no icon made before its event loop runs.
            Event::NewEvents(StartCause::Init) => {
                let tell = tell.clone();
                let tray = Tray::new(move |choice| {
                    tell.send_event(News::Chosen(choice)).ok();
                });
                match (tray, agent.take()) {
                    (Ok(tray), Some(agent)) => shown = Some(Shown::new(agent, tray)),
                    (Err(reason), _) => {
                        eprintln!("phonepaste: could not show the icon: {reason}");
                        *control_flow = ControlFlow::ExitWithCode(1);
                        return;
                    }
                    (Ok(_), None) => {}
                }
            }
            Event::UserEvent(News::Chosen(Choice::Quit)) => {
                *control_flow = ControlFlow::Exit;
                return;
            }
            Event::UserEvent(news) => {
                if let Some(shown) = &mut shown {
                    shown.hear(news);
                }
            }
            _ => {}
        }
        if let Some(shown) = &mut shown {
            shown.refresh();
            *control_flow = if shown.agent.pairing.is_open() {
                ControlFlow::WaitUntil(Instant::now() + WHILE_PAIRING)
            } else {
                ControlFlow::Wait
            };
        }
    })
}

fn start(
    agent: &Agent,
    options: Options,
    runtime: &tokio::runtime::Runtime,
    tell: &EventLoopProxy<News>,
) {
    // Telling fails only once the event loop has stopped, and the agent with it.
    if agent.devices.all().is_empty() && options.allowed_senders.is_empty() {
        agent.pairing.open();
    }
    agent.appear_on_the_wifi();
    let (receiving, told) = (agent.receive(), tell.clone());
    runtime.spawn(async move {
        if let Err(reason) = receiving.await {
            told.send_event(News::NotReceiving(reason)).ok();
        }
    });
    let told = tell.clone();
    runtime.spawn(async move {
        let say = |text| {
            told.send_event(News::AboutScripts(text)).ok();
        };
        if let Err(reason) = receive_from_scripts(options, say).await {
            told.send_event(News::AboutScripts(reason)).ok();
        }
    });
    let told = tell.clone();
    GlobalHotKeyEvent::set_event_handler(Some(move |event: GlobalHotKeyEvent| {
        if event.state == HotKeyState::Pressed {
            told.send_event(News::HotkeyPressed).ok();
        }
    }));
}

struct Shown {
    agent: Agent,
    tray: Tray,
    /// Kept because dropping it would release the hotkey.
    hotkey: Option<GlobalHotKeyManager>,
    about_scripts: Option<String>,
    trouble: Option<String>,
}

impl Shown {
    const fn new(agent: Agent, tray: Tray) -> Self {
        Self {
            agent,
            tray,
            hotkey: None,
            about_scripts: None,
            trouble: None,
        }
    }

    fn hear(&mut self, news: News) {
        let Agent {
            devices, pairing, ..
        } = &self.agent;
        match news {
            News::AboutScripts(text) => self.about_scripts = Some(text),
            News::NotReceiving(reason) => self.trouble = Some(reason),
            News::HotkeyPressed => self.agent.send_clipboard(),
            News::Chosen(Choice::AddDevice) => pairing.open(),
            News::Chosen(Choice::StopAdding) => pairing.close(),
            News::Chosen(Choice::UseWifi) => devices.set_wifi(!devices.use_wifi()),
            News::Chosen(Choice::HotkeyTo(device)) => devices.send_hotkey_to(&device),
            News::Chosen(Choice::Remove(device)) => devices.forget(&device),
            News::Chosen(Choice::LaunchAtLogin) => Tray::switch_launch_at_login(),
            News::Chosen(Choice::Quit) => {}
        }
    }

    fn refresh(&mut self) {
        let Agent {
            devices, pairing, ..
        } = &self.agent;
        let hotkey_goes_to = devices.hotkey_goes_to();
        // Claimed only while it does something, so that other apps can have it.
        if hotkey_goes_to.is_none() {
            self.hotkey = None;
        } else if self.hotkey.is_none() {
            match hotkey::claim() {
                Ok(claimed) => self.hotkey = Some(claimed),
                Err(reason) => {
                    self.trouble = Some(format!("{} is taken: {reason}", hotkey::NAME));
                }
            }
        }
        self.tray.show(View {
            status: self.trouble.clone().unwrap_or_else(|| {
                phonepaste::status(devices, pairing, network::machine_addresses())
            }),
            about_scripts: self.about_scripts.clone(),
            devices: devices.all(),
            hotkey_goes_to: hotkey_goes_to.map(|device| device.fingerprint),
            adding: pairing.is_open(),
            use_wifi: devices.use_wifi(),
            at_login: Tray::launches_at_login(),
        });
    }
}
