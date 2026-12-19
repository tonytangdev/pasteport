//! Everything that touches the operating system. Adapters decide nothing: see
//! AGENTS.md.

mod agent;
mod bonjour;
mod courier;
mod doorway;
mod encryption;
pub(crate) mod event_loop;
mod hotkey;
#[cfg(any(target_os = "macos", windows))]
mod login;
mod network;
mod notifications;
mod person;
mod releases;
mod shown;
mod storage;
mod this_computer;
#[cfg_attr(not(any(target_os = "macos", windows)), path = "no_tray.rs")]
mod tray;
mod updates;
mod view;
#[cfg_attr(not(target_os = "macos"), path = "no_window.rs")]
mod window;
