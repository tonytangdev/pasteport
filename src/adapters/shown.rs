//! The agent as the person sees it: the menu, the window and the hotkey.

use phonepaste::{Desktop, Shortcut, Sound};
use tao::event_loop::{EventLoopProxy, EventLoopWindowTarget};

use super::agent::Agent;
use super::event_loop::News;
use super::person::Question;
use super::this_computer::ThisComputer;
use super::tray::{Choice, Tray, View};
use super::updates::Updating;
use super::view::Pressed;
use super::window::Window;
use super::{hotkey, network};

const FEEDBACK: &str = "mailto:phonepaste@tonytang.dev?subject=PhonePaste%20feedback%20%28Mac%29";

pub(crate) struct Shown {
    agent: Agent,
    updating: Option<Updating>,
    tray: Tray,
    tell: EventLoopProxy<News>,
    window: Option<Window>,
    question: Option<Question>,
    hotkeys: Option<hotkey::Claimed>,
    about_scripts: Option<String>,
    trouble: Option<String>,
}

impl Shown {
    pub(crate) const fn new(
        agent: Agent,
        updating: Option<Updating>,
        tray: Tray,
        tell: EventLoopProxy<News>,
    ) -> Self {
        Self {
            agent,
            updating,
            tray,
            tell,
            window: None,
            question: None,
            hotkeys: None,
            about_scripts: None,
            trouble: None,
        }
    }

    /// Whether it has to be looked at again soon, without any news.
    pub(crate) fn is_changing(&self) -> bool {
        self.window.is_some() || self.agent.pairing.is_open()
    }

    pub(crate) fn add_device(&mut self, target: &EventLoopWindowTarget<News>) {
        if let Some(window) = &self.window {
            window.come_to_front();
            return;
        }
        self.agent.pairing.open();
        let tell = self.tell.clone();
        let computer = self.agent.pairing.me().name.clone();
        self.window = Window::open(target, computer, move |pressed| {
            tell.send_event(News::Pressed(pressed)).ok();
        });
    }

    pub(crate) fn hear(&mut self, news: News, target: &EventLoopWindowTarget<News>) {
        let devices = &self.agent.devices;
        match news {
            News::AboutScripts(text) => self.about_scripts = Some(text),
            News::NotReceiving(reason) => self.trouble = Some(reason),
            News::HotkeyPressed(shortcut) => self.agent.send_clipboard(shortcut),
            News::ToCompare(question) => self.ask(question),
            News::Pressed(pressed) => self.follow(pressed),
            News::Chosen(Choice::AddDevice) => self.add_device(target),
            News::Chosen(Choice::UseWifi) => devices.set_wifi(!devices.use_wifi()),
            News::Chosen(Choice::HotkeyTo(device)) => devices.send_hotkey_to(&device),
            News::Chosen(Choice::Remove(device)) => devices.forget(&device),
            News::Chosen(Choice::LaunchAtLogin) => Tray::switch_launch_at_login(),
            News::Chosen(Choice::SendFeedback) => send_feedback(),
            News::Chosen(Choice::Update) => {
                if let Some(updating) = &self.updating {
                    updating.choose();
                }
            }
            News::Chosen(Choice::UpdatesByItself) => {
                if let Some(updating) = &self.updating {
                    updating.switch_by_itself();
                }
            }
            // Whatever it was, the menu is looked at again after any news.
            News::DevicesChanged
            | News::UpdatesChanged
            | News::Restart
            | News::Chosen(Choice::Quit) => {}
        }
    }

    fn ask(&mut self, question: Question) {
        if self.window.is_some() {
            self.question = Some(question);
        } else {
            eprintln!("phonepaste: there is no window to compare the codes in");
            (question.answer)(false);
        }
    }

    fn follow(&mut self, pressed: Pressed) {
        match pressed {
            Pressed::Ready => {
                if let Some(window) = &mut self.window {
                    window.is_ready();
                }
            }
            Pressed::Same(code) => self.answer(&code, true),
            Pressed::Different(code) => self.answer(&code, false),
            Pressed::Again => self.agent.pairing.open(),
            Pressed::LaunchAtLogin => Tray::switch_launch_at_login(),
            Pressed::Close => {
                self.agent.pairing.close();
                self.question = None;
                self.window = None;
            }
        }
    }

    /// Only about the code that was on screen: another phone may have called
    /// while the person was clicking.
    fn answer(&mut self, code: &str, same: bool) {
        if let Some(question) = self.question.take_if(|question| question.code == code) {
            (question.answer)(same);
        }
    }

    /// Gives the reason if some hotkey does not work.
    fn claim_hotkeys(&mut self, wanted: Vec<Shortcut>) -> Option<String> {
        if !self.hotkeys.as_ref().is_some_and(|h| h.covers(&wanted)) {
            // Let go first, or the new ones would find them taken.
            self.hotkeys = None;
        }
        if self.hotkeys.is_none() && !wanted.is_empty() {
            match hotkey::claim(wanted) {
                Ok(claimed) => self.hotkeys = Some(claimed),
                Err(reason) => return Some(format!("The shortcuts do not work: {reason}")),
            }
        }
        let taken = &self.hotkeys.as_ref()?.taken;
        let names: Vec<_> = taken.iter().copied().map(hotkey::name).collect();
        (!names.is_empty()).then(|| format!("Taken by another app: {}", names.join(", ")))
    }

    pub(crate) fn refresh(&mut self) {
        let shortcuts = self.agent.devices.shortcuts();
        let without_hotkey = self.claim_hotkeys(shortcuts.iter().map(|(s, _)| *s).collect());
        let Agent {
            devices, pairing, ..
        } = &self.agent;
        if let Some(window) = &mut self.window {
            window.show(&pairing.adding(network::machine_addresses()));
        }
        self.tray.show(View {
            status: self.trouble.clone().or(without_hotkey).unwrap_or_else(|| {
                phonepaste::status(devices, pairing, network::machine_addresses())
            }),
            about_scripts: self.about_scripts.clone(),
            devices: devices.all(),
            shortcuts: shortcuts
                .into_iter()
                .map(|(shortcut, device)| (shortcut, device.fingerprint))
                .collect(),
            use_wifi: devices.use_wifi(),
            at_login: Tray::launches_at_login(),
            updates: self.updating.as_ref().map(Updating::about),
        });
    }
}

fn send_feedback() {
    if ThisComputer.open_url(FEEDBACK).is_err() {
        ThisComputer.notify(
            "Send your feedback to phonepaste@tonytang.dev",
            Sound::Silent,
        );
    }
}
