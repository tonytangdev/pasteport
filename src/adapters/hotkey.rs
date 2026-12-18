//! The hotkey that sends the clipboard.

use global_hotkey::hotkey::{Code, HotKey, Modifiers};
use global_hotkey::{GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState};
use pasteport::Device;
use tao::event::Event;
use tao::event_loop::{ControlFlow, EventLoopBuilder};

use super::this_computer::ThisComputer;

/// Sends the clipboard to `device` whenever the hotkey is pressed. Never
/// returns: the operating system delivers hotkeys to the main thread's event
/// loop, which this becomes.
pub(crate) fn send_on_hotkey(device: Device) -> Result<(), String> {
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
