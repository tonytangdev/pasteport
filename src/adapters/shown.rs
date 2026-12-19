//! The agent as the person sees it: the menu, the window and the hotkey.

use global_hotkey::GlobalHotKeyManager;
use tao::event_loop::{EventLoopProxy, EventLoopWindowTarget};

use super::agent::Agent;
use super::event_loop::News;
use super::person::Question;
use super::tray::{Choice, Tray, View};
use super::updates::Updating;
use super::view::Pressed;
use super::window::Window;
use super::{hotkey, network};

pub(crate) struct Shown {
    agent: Agent,
    updating: Option<Updating>,
    tray: Tray,
    tell: EventLoopProxy<News>,
    window: Option<Window>,
    question: Option<Question>,
    /// Kept because dropping it would release the hotkey.
    hotkey: Option<GlobalHotKeyManager>,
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
            hotkey: None,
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
            News::HotkeyPressed => self.agent.send_clipboard(),
            News::ToCompare(question) => self.ask(question),
            News::Pressed(pressed) => self.follow(pressed),
            News::Chosen(Choice::AddDevice) => self.add_device(target),
            News::Chosen(Choice::UseWifi) => devices.set_wifi(!devices.use_wifi()),
            News::Chosen(Choice::HotkeyTo(device)) => devices.send_hotkey_to(&device),
            News::Chosen(Choice::Remove(device)) => devices.forget(&device),
            News::Chosen(Choice::LaunchAtLogin) => Tray::switch_launch_at_login(),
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
            News::UpdatesChanged | News::Restart | News::Chosen(Choice::Quit) => {}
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

    pub(crate) fn refresh(&mut self) {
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
        if let Some(window) = &mut self.window {
            window.show(&pairing.adding(network::machine_addresses()));
        }
        self.tray.show(View {
            status: self.trouble.clone().unwrap_or_else(|| {
                phonepaste::status(devices, pairing, network::machine_addresses())
            }),
            about_scripts: self.about_scripts.clone(),
            devices: devices.all(),
            hotkey_goes_to: hotkey_goes_to.map(|device| device.fingerprint),
            use_wifi: devices.use_wifi(),
            at_login: Tray::launches_at_login(),
            updates: self.updating.as_ref().map(Updating::about),
        });
    }
}
