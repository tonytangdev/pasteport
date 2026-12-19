//! The window in which a device is added. Its page is in `assets/window/`.

use phonepaste::Adding;
use tao::dpi::LogicalSize;
use tao::event_loop::EventLoopWindowTarget;
use tao::window::WindowBuilder;
use wry::{WebView, WebViewBuilder};

use super::view::Pressed;
use super::{hotkey, login};

/// The page lays its blocks out for exactly this.
const SIZE: LogicalSize<f64> = LogicalSize::new(840.0, 520.0);

/// Nothing is loaded from anywhere: names come from strangers, and the page
/// answers for the person.
const PAGE: [&str; 5] = [
    "<!doctype html><html lang=\"en\"><meta charset=\"utf-8\"><title>PhonePaste</title>\
     <meta http-equiv=\"Content-Security-Policy\" content=\"default-src 'none'; \
     style-src 'unsafe-inline'; script-src 'unsafe-inline'\"><style>",
    include_str!("../../assets/window/style.css"),
    "</style>",
    include_str!("../../assets/window/page.html"),
    include_str!("../../assets/window/script.js"),
];
const QR: &str = include_str!("../../assets/window/qr.svg");

pub(crate) struct Window {
    /// Before the window it is drawn in, which has to outlive it.
    page: WebView,
    frame: tao::window::Window,
    computer: String,
    is_ready: bool,
    shown: String,
    is_asking: bool,
}

impl Window {
    /// None when it could not be opened.
    pub(crate) fn open<T>(
        target: &EventLoopWindowTarget<T>,
        computer: String,
        pressed: impl Fn(Pressed) + 'static,
    ) -> Option<Self> {
        let window = WindowBuilder::new()
            .with_title("PhonePaste")
            .with_inner_size(SIZE)
            .with_resizable(false)
            .with_maximizable(false)
            .build(target)
            .map_err(|reason| eprintln!("phonepaste: could not open the window: {reason}"))
            .ok()?;
        let [head, style, middle, body, script] = PAGE;
        let body = body.replace("<!-- qr -->", QR);
        let page = WebViewBuilder::new()
            .with_html(format!(
                "{head}{style}{middle}{body}<script>{script}</script></html>"
            ))
            .with_incognito(true)
            .with_navigation_handler(|to| to == "about:blank")
            .with_ipc_handler(move |said| {
                if let Some(what) = Pressed::from_page(said.body()) {
                    pressed(what);
                }
            })
            .build(&window)
            .map_err(|reason| eprintln!("phonepaste: could not draw the window: {reason}"))
            .ok()?;
        window.set_focus();
        Some(Self {
            page,
            frame: window,
            computer,
            is_ready: false,
            shown: String::new(),
            is_asking: false,
        })
    }

    pub(crate) fn come_to_front(&self) {
        self.frame.set_minimized(false);
        self.frame.set_focus();
    }

    /// The page has loaded, and can be told what to show.
    pub(crate) fn is_ready(&mut self) {
        self.is_ready = true;
    }

    pub(crate) fn show(&mut self, adding: &Adding) {
        if !self.is_ready {
            return;
        }
        let script = self.script(adding);
        if script != self.shown {
            if let Err(reason) = self.page.evaluate_script(&script) {
                eprintln!("phonepaste: could not change the window: {reason}");
            }
            self.shown = script;
        }
        let is_asking = matches!(adding, Adding::Comparing { .. });
        if is_asking && !self.is_asking {
            self.come_to_front();
        }
        self.is_asking = is_asking;
    }

    fn script(&self, adding: &Adding) -> String {
        let (mut phone, mut code, mut address, mut keys) = ("", "", String::new(), "");
        let stage = match adding {
            Adding::Looking { or_type } => {
                address = or_type.map(|a| a.to_string()).unwrap_or_default();
                "looking"
            }
            Adding::Comparing {
                phone: name,
                code: c,
            } => {
                (phone, code) = (name, c);
                "comparing"
            }
            Adding::WaitingForPhone { phone: name } => {
                phone = name;
                "waiting"
            }
            Adding::Paired {
                phone: name,
                hotkey,
            } => {
                phone = name;
                if *hotkey {
                    keys = hotkey::NAME;
                }
                "paired"
            }
            Adding::CodesDiffered => "differed",
            Adding::RanOut => "over",
        };
        let login = match (login::is_possible(), login::is_on()) {
            (false, _) => "",
            (true, true) => "on",
            (true, false) => "off",
        };
        let parts = [
            ("stage", stage),
            ("computer", &self.computer),
            ("phone", phone),
            ("code", code),
            ("address", &address),
            ("hotkey", keys),
            ("login", login),
        ]
        .map(|(name, text)| format!("{name}:\"{}\"", escaped(text)));
        format!("show({{{}}})", parts.join(","))
    }
}

/// Everything but plain letters and digits by number, so that no name can end
/// the string it is in.
fn escaped(text: &str) -> String {
    text.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() {
                c.to_string()
            } else {
                format!("\\u{{{:x}}}", u32::from(c))
            }
        })
        .collect()
}
