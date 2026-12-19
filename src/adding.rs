//! How adding a device is going, for whoever looks at this computer.

use std::net::Ipv4Addr;

use crate::Shortcut;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Adding {
    Looking {
        /// What to type on the phone where the Wi-Fi hides devices from each other.
        or_type: Option<Ipv4Addr>,
    },
    Comparing {
        phone: String,
        code: String,
    },
    /// The codes are the same here; the phone's person has yet to say so.
    WaitingForPhone {
        phone: String,
    },
    Paired {
        phone: String,
        /// What sends the clipboard to it, if it can receive.
        shortcut: Option<Shortcut>,
    },
    CodesDiffered,
    /// Nobody came in time.
    RanOut,
}
