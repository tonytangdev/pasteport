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
| Computer | Android | Ctrl+Option+Cmd+V (Ctrl+Alt+Win+V) sends the clipboard | Text lands on the clipboard; a link arrives as a notification |

Status: early. The desktop agent works on macOS and is written to be
portable, but has not been run on Windows or Linux yet. There is no tray icon,
launch at login or iOS support yet.

## Run

    cargo run -- --allow my-phone --send-to my-phone

`--send-to` names the device that the hotkey **Ctrl+Option+Cmd+V**
(Ctrl+Alt+Win+V on Windows) sends this computer's clipboard to. On the phone,
text lands on the clipboard and a link arrives as a notification to tap.

`--allow` takes a tailnet device name or address and can be repeated. A name
must lead to a tailnet address; an address typed by hand is taken as it is. Only
allowed devices can make this computer do anything. The agent listens on this
computer's Tailscale address only (port 7777, change with `--port`), so it is
not reachable from the local network, and it refuses to start without Tailscale.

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
- The phone listens on all its network interfaces, not only Tailscale; it
  relies on accepting sends only from the computer's address. A computer
  entered by name is only ever recognised by its tailnet addresses.
- IPv4 only: send to the computer's 100.x address or a name that resolves to it.

### From Android, with the pasteport app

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

### From Android, without the app (HTTP Shortcuts)

Option names are from the app's documentation (http-shortcuts.rmy.ch).

The quick way: `android/http-shortcuts-pasteport.json` holds both shortcuts below,
ready to import (main menu → "Import / Export" → import from file or URL).
Change the address in it if this computer's Tailscale address differs.

By hand, to share a link or text:

1. Main menu → "Global Variables" → add a **Static Variable** named `shared`.
   In its advanced settings tick "Allow Receiving Value from Share Dialog"
   (the app's FAQ calls it "Allow 'Share...'") and choose "text".
2. Create a regular HTTP shortcut: method `POST`, URL
   `http://<this-computer>:7777/send`. "Import from cURL" accepts a pasted
   command as a starting point.
3. Request body: custom text, content type `text/plain`. Use the `{ }` button
   to insert `shared` as the whole body.
4. Share from any app and pick the shortcut.

Send the clipboard:

1. Add a variable of type **Clipboard Content** and a second shortcut whose
   body is that variable.
2. In that shortcut's "Trigger & Execution Settings" tick "Allow triggering
   via Quick Settings Tile", then add the "Trigger shortcut" tile to Quick
   Settings. Android 10+ gives an empty clipboard to shortcuts that run in the
   background.

## Develop

    make check    # everything CI runs: repository rules, formatting, lints, dependency policy, tests, the Android build
    make fix      # apply formatting
    make hooks    # run the checks before every commit (once per clone)

`make check` needs [cargo-deny](https://github.com/EmbarkStudios/cargo-deny)
(`cargo install --locked cargo-deny`), JDK 17 and the Android SDK. Lints are
strict and warnings are errors on both halves; [AGENTS.md](AGENTS.md) has the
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
