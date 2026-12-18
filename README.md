# Pasteport

Send a link or a piece of text from one of your devices to this computer over
your tailnet. A web link opens in the default browser; anything else lands on
the clipboard. Nothing asks for confirmation.

It runs over [Tailscale](https://tailscale.com), so it works from anywhere
with no server, no account and no pairing step: only devices on your own
tailnet can reach each other, and only the ones you name are listened to.

| From | To | How | What happens |
|---|---|---|---|
| Android | Computer | Share sheet, or a Quick Settings tile for the clipboard | A link opens in the browser; text lands on the clipboard |
| iPhone, iPad | Computer | Share sheet, or the app's Paste button for the clipboard | The same |
| Computer | Android | Ctrl+Option+Cmd+V (Ctrl+Alt+Win+V) sends the clipboard | Text lands on the clipboard; a link arrives as a notification |

Status: early. The desktop agent works on macOS and is written to be
portable, but has not been run on Windows or Linux yet. The iOS app only sends: iOS does not let an app keep
listening in the background, so a computer cannot send to it.

## Run

On a Mac, build the app, move it to Applications and open it:

    make mac-app
    mv target/Pasteport.app /Applications/
    open /Applications/Pasteport.app --args --allow my-phone --send-to my-phone

Its icon in the menu bar says what it is doing and holds **Launch at login**,
which starts it with the options it was running with when you ticked it. To
change them, quit, open it with the new ones, then untick and tick it again.

Elsewhere, or to try it without installing (Linux has no icon, and only macOS
has launch at login so far):

    cargo run -- --allow my-phone --send-to my-phone

`--send-to` names the device that the hotkey **Ctrl+Option+Cmd+V**
(Ctrl+Alt+Win+V on Windows) sends this computer's clipboard to. On the phone,
text lands on the clipboard and a link arrives as a notification to tap.

`--allow` takes a tailnet device name or address and can be repeated. A name
must lead to a tailnet address; an address typed by hand is taken as it is. Only
allowed devices can make this computer do anything. The agent listens on this
computer's Tailscale address only (port 7777, change with `--port`), so it is
not reachable from the local network, and it waits for Tailscale to connect.

## Send

    POST http://<this-computer>:7777/send
    body: the link or text, as plain text

| Reply | Meaning |
|---|---|
| `200 opened` | The body was a single `http`/`https` link and was opened. |
| `200 offered` | The same, from a phone: the link is waiting in a notification. |
| `200 copied` | Anything else; it is on the clipboard. |
| `400` | The body was empty. |
| `403` | The sending device is not allowed, or the request came from a web page. |
| `404` | Not a `POST` to `/send` (a computer answers `405` to another method). |
| `413` | The body was larger than 1 MiB. |
| `500` | The device could not open, offer or copy it. |

Copied text is never shown in the notification, and clipboard managers are
asked not to keep it, since it is often a password or a code. An opened link is
announced by its site only.

## Known limits

- The Tailscale address is recognised by its range (100.64.0.0/10), which some
  carrier networks also use. On such a network with Tailscale off, the agent
  could start on the wrong interface; the allowlist still applies.
- The iOS app sends to tailnet addresses only, even when one is typed by hand.
- The Android phone listens on all its network interfaces, not only Tailscale; it
  relies on accepting sends only from the computer's address. A computer
  entered by name is only ever recognised by its tailnet addresses.
- IPv4 only: send to the computer's 100.x address or a name that resolves to it.

### From Android

Download `pasteport.apk` from the
[latest release](https://github.com/tonytangdev/pasteport/releases/latest) on the
phone and open it; Android asks once to allow installs from the browser. Open
pasteport once and enter this computer's Tailscale name or address. After that:

- **Share** a link or text from any app and pick pasteport.
- **Clipboard**: add the "Clipboard to computer" tile to Quick Settings; one
  tap sends the phone's clipboard.

Either way the phone shows one line saying what the computer did with it.

The app also listens for the computer (port 7777), which is why it keeps a
permanent "Listening for your computer" notification. It accepts sends only
from the computer whose address was entered.

A newer release installs over the older one and keeps the address. A build you
made yourself is signed with another key, so uninstall it first and enter the
address again.

To build it instead, run `cd android && ./gradlew :app:assembleDebug`; the app is
`android/app/build/outputs/apk/debug/app-debug.apk`.

### From iPhone or iPad

It is not on the App Store yet. To run it on your own device you need a Mac with
Xcode, an Apple developer account, and iOS or iPadOS 18 or later:

1. Write your team's ID in `ios/Config/Local.xcconfig`, which git ignores:
   `DEVELOPMENT_TEAM = ABCDE12345`
2. Open `ios/Pasteport.xcodeproj` and change both bundle identifiers and the app
   group to ones your team owns, unless it is the team that publishes pasteport.
3. Run it on the device, then enter this computer's Tailscale name or address.

After that:

- **Share** a link or text from any app and pick Pasteport.
- **Clipboard**: open Pasteport and tap Paste.

## Develop

    make check    # everything CI runs: repository rules, formatting, lints, dependency policy, tests, the Android and iOS builds
    make fix      # apply formatting
    make hooks    # run the checks before every commit (once per clone)

`make check` needs [cargo-deny](https://github.com/EmbarkStudios/cargo-deny)
(`cargo install --locked cargo-deny`), JDK 17 and the Android SDK, and on a Mac
Xcode 26 or later for the iOS app; elsewhere that part is skipped. Lints are
strict and warnings are errors everywhere; [AGENTS.md](AGENTS.md) has the
rules for contributors, human or not.

### Release the Android app

Push a version tag from `main`:

    git tag v0.1.0 && git push origin v0.1.0

The tag becomes the app's version. Once `make check` passes on it and the
`release` environment is approved, the signed app appears under Releases.

The environment holds the signing key as two secrets: `ANDROID_KEYSTORE_BASE64`
(a PKCS12 keystore with one key) and `ANDROID_KEYSTORE_PASSWORD`. Every release
must use the same key, or phones refuse the update.

## License

MIT. See [LICENSE](LICENSE).
