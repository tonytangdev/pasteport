//! Everything that touches the operating system. Adapters decide nothing: see
//! AGENTS.md.

pub(crate) mod event_loop;
mod hotkey;
#[cfg(any(target_os = "macos", windows))]
mod login;
mod network;
mod this_computer;
#[cfg_attr(not(any(target_os = "macos", windows)), path = "no_tray.rs")]
mod tray;
