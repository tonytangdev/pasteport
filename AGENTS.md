# Working on PhonePaste

Read `README.md` for what PhonePaste does. This file holds what the README and
the linters cannot tell you.

## The gate

`make check` is the gate: a change is done when it passes, and CI runs the same
targets. `make fix` applies formatting. `make hooks` turns on the pre-commit
hook, once per clone.

When the gate goes red, fix the code. The lint configuration (`[lints]` in
`Cargo.toml`, `clippy.toml`, `deny.toml`, `android/app/detekt.yml`,
`android/app/lint.xml`, `ios/.swift-format`, `.editorconfig`) changes only with a written reason
beside the change, and a suppression is the narrowest one that works with its
reason attached: `#[expect(lint, reason = "...")]` in Rust, `@Suppress` plus a
comment on the line above in Kotlin; a comment on the line above in Swift. Say in your summary which you added and
why.

`make check-rules` holds the rest of this file to account where a script can
(`scripts/check-*`). Their messages say what to do. What follows is the
judgement they cannot make.

## Code

- A file stays under 300 lines. One that grows past it is doing two jobs:
  split it by responsibility.
- A comment says **why**: a constraint, a risk, a reason the obvious way is
  wrong. Names say what. Doc comments are optional for the same reason, and a
  comment that the code already says is deleted.

## Privacy

The repository is public. Every address and device name in code, tests, docs
and commit messages is one of the examples: `100.64.0.10` for the computer,
`100.64.0.20` for the phone, other devices in `100.64.0.x`, `my-phone`,
`macbook-pro`, `mac.tail1234.ts.net`. Values read from the machine you run on
(`tailscale status`, hostnames, home paths) stay out of every file.
The check catches addresses and tailnet names; device names are on you.

What is sent is often a password: it reaches the clipboard and nothing else.
Logs, notifications and error messages name the site of a link at most. The
desktop agent logs through `log_problem` only; the Android and iOS apps keep
no log.

## Architecture: hexagonal

The **core** decides; **adapters** touch the world; a **port** is the interface
between them, owned by the core.

| | Core | Port | Adapters |
|---|---|---|---|
| Desktop agent | every other file in `src/` | `Desktop`, `Person`, `Memory`, `Courier`, `Releases` | `src/main.rs`, `src/adapters/`; stand-ins in tests |
| Android app | every other main source file | `Phone`, `Neighbourhood`, `Tailnet` | `*Activity.kt`, `*Service.kt`, `*Receiver.kt`, `Settings.kt`, `screens/`; stand-ins in tests |
| iOS app | `ios/PhonePasteKit/Sources/PhonePasteCore/` | `Neighbourhood` | every other source file in `ios/`; stand-ins in tests |

A file is core unless its name or folder makes it an adapter, so new code
lands under the strict rule by default. Looking a device name up is a port too,
small enough to be a function: the adapter returns every address it finds, and
the core decides which count.

- A decision (is this a link, is this sender allowed, what to tell the person)
  lives in the core and is tested there.
- A call to the operating system, a framework or a UI toolkit lives in an
  adapter, which decides nothing.
- A new platform (Windows, iOS) or capability (tray icon, config file, launch
  at login) arrives as a new adapter, or as a new method on a port when the
  core needs something new from the world.
- A port reports that something failed and which kind of failure it was, never
  the system's own error text: that can quote what was sent.
- Dependencies point inwards: the core never names an adapter, `android.*`,
  or a crate outside the short list in `scripts/check-architecture.sh`.
  Growing that list is the owner's decision.

The iOS core imports nothing, not even Foundation.

Known gap: the desktop and Android cores speak HTTP themselves (`axum` to
receive; `java.net`), which a strict reading puts in adapters. iOS does not. Report a gap you find instead of
copying it.

## One protocol, two implementations

For what a send means, the iOS app has no code: the computer decides, also for what
it hands over when the app asks (`/collect` in `protocol/pairing.md`). Each of the other two has its own code for what a send means. `protocol/sends.txt` is the
contract: both incoming test suites send every line of it. A change to what
counts as a link starts with a line there, then both halves until they pass.

`protocol/pairing.md` is the contract for pairing and for who may send, with
examples in `protocol/pairing.txt` that every suite checks. A change to it can
lock paired devices out or let a stranger in, so it is the owner's decision.

## Tests

Tests go through the agreed seams, with real sockets on localhost:

- **Incoming**: the HTTP API with a fake behind the port (`tests/send.rs`,
  `tests/pairing.rs`, `tests/away.rs`, `tests/collecting.rs`, `ReceivingTest.kt`). The listener stand-in there lets a test choose which
  address a send comes from.
- **Outgoing**: a send against a stand-in device (`tests/outgoing.rs`,
  `SendToComputerTest.kt`, `PairingTest.kt`, `SendToComputerTests.swift`,
  `SendAwayTests.swift`, `CollectingTests.swift`,
  `PairingTests.swift`).
- **Updating**: what the Mac app offers and does about a newer version, with a
  stand-in for the releases (`tests/updating.rs`), which needs no socket.
- **Starting**: the desktop agent's command line and the address scripts reach
  (`tests/starting.rs`), which need no socket.

Every test is **behavioural**: it states what a person or a device observes,
in a name that reads as a sentence, and uses stand-ins, not a mocking library.
It keeps passing through any refactor that leaves behaviour alone.

Write a test when it can fail for a reason someone would care about. Leave out
the rest: a test of a private helper, of a constant or a message repeated word
for word, of the language or a library, or a second test of a behaviour another
one already pins.

Behaviour that the seams cannot reach is a sign that a decision sits in an
adapter: move it into the core, then test it there.

## Safety on the owner's machine

Verify with tests, not by running the desktop agent: a successful send opens
the owner's browser or overwrites their clipboard, and an agent may already be
listening on port 7777.

## Look

The apps draw one picture: the computer and the device as two blocks that plug
into each other, and what is sent as a sheet of paper. How far apart they are and
where the parcel is come from what the core says (`Delivery`, `Problem`,
`Whereabouts`, `PairingStep`). Android draws it in `screens/` with Compose
Foundation, without Material; iOS in `ios/Shared/Plug/`; the desktop agent, while it
adds a device (`Adding`), in `assets/window/`. Change them together.

- The paper never shows what was sent, and is never see-through.
- What moves starts where the person tapped, and crosses no text.
- Both answers to the code look the same, so that neither is the one to tap
  without looking.
- A screen has to work with the largest text, in the dark, and on a tablet both
  ways round.

## Words

computer, phone, device, sender, send, delivery; a computer **opens** a link, a
phone **offers** one. Use these in code, tests and messages.
