//! The event loop everything runs under.

use std::time::{Duration, Instant};

use global_hotkey::{GlobalHotKeyEvent, HotKeyState};
use phonepaste::{Options, Shortcut};
use tao::event::{Event, StartCause, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy};

use super::agent::{Agent, receive_from_scripts};
use super::hotkey;
use super::person::Question;
use super::releases;
use super::shown::Shown;
use super::tray::{Choice, Tray};
use super::updates::Updating;
use super::view::Pressed;

/// How soon the window and the menu show that a phone has paired.
const WHILE_PAIRING: Duration = Duration::from_secs(1);

pub(crate) enum News {
    AboutScripts(String),
    /// Only to have the menu and the hotkey looked at again.
    DevicesChanged,
    NotReceiving(String),
    Chosen(Choice),
    HotkeyPressed(Shortcut),
    ToCompare(Question),
    Pressed(Pressed),
    UpdatesChanged,
    /// A newer version is in place.
    Restart,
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
        // No Dock icon: the agent has a window only while a device is added.
        event_loop.set_activation_policy(ActivationPolicy::Accessory);
    }
    let tell = event_loop.create_proxy();
    let (to_compare, changed) = (tell.clone(), tell.clone());
    let agent = Agent::new(
        move |question| {
            to_compare.send_event(News::ToCompare(question)).ok();
        },
        move || {
            changed.send_event(News::DevicesChanged).ok();
        },
    )
    .map_err(|e| format!("could not read what was saved: {e}"))?;
    let runtime = tokio::runtime::Runtime::new().map_err(|e| format!("could not start: {e}"))?;
    start(&agent, options, &runtime, &tell);

    let mut shown: Option<Shown> = None;
    let mut agent = Some(agent);
    event_loop.run(move |event, target, control_flow| {
        // Dropping the runtime would stop the agent.
        let _keep_working = &runtime;
        match event {
            // macOS shows no icon made before its event loop runs.
            Event::NewEvents(StartCause::Init) => {
                let told = tell.clone();
                let tray = Tray::new(move |choice| {
                    told.send_event(News::Chosen(choice)).ok();
                });
                match (tray, agent.take()) {
                    (Ok(tray), Some(agent)) => {
                        let is_first_time = agent.pairing.is_open();
                        let mut new = Shown::new(agent, Updating::start(&tell), tray, tell.clone());
                        if is_first_time {
                            new.add_device(target);
                        }
                        shown = Some(new);
                    }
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
            Event::UserEvent(News::Restart) => {
                if let Err(reason) = releases::start_once_this_has_quit() {
                    eprintln!("phonepaste: could not start the new version: {reason}");
                }
                *control_flow = ControlFlow::Exit;
                return;
            }
            Event::UserEvent(news) => {
                if let Some(shown) = &mut shown {
                    shown.hear(news, target);
                }
            }
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => {
                if let Some(shown) = &mut shown {
                    shown.hear(News::Pressed(Pressed::Close), target);
                }
            }
            _ => {}
        }
        if let Some(shown) = &mut shown {
            shown.refresh();
            *control_flow = if shown.is_changing() {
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
        if event.state == HotKeyState::Pressed
            && let Some(shortcut) = hotkey::pressed(event.id)
        {
            told.send_event(News::HotkeyPressed(shortcut)).ok();
        }
    }));
}
