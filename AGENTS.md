# Working on pasteport

Read `README.md` for what pasteport does. This file holds what the README and
the linters cannot tell you.

## The gate

`make check` is the gate: a change is done when it passes, and CI runs the same
targets. `make fix` applies formatting. `make hooks` turns on the pre-commit
hook, once per clone.

When the gate goes red, fix the code. The lint configuration (`[lints]` in
`Cargo.toml`, `clippy.toml`, `deny.toml`, `android/app/detekt.yml`,
`android/app/lint.xml`, `.editorconfig`) changes only with a written reason
beside the change, and a suppression is the narrowest one that works with its
reason attached: `#[expect(lint, reason = "...")]` in Rust, `@Suppress` plus a
comment in Kotlin. Say in your summary which you added and why.

## Privacy

The repository is public. Every address and device name in code, tests, docs
and commit messages is one of the examples: `100.64.0.10` for the computer,
`100.64.0.20` for the phone, other devices in `100.64.0.x`, `my-phone`,
`macbook-pro`, `mac.tail1234.ts.net`. Values read from the machine you run on
(`tailscale status`, hostnames, home paths) stay out of every file.
`make check-privacy` catches addresses and tailnet names; device names are on
you.

What is sent is often a password: it reaches the clipboard and nothing else.
Logs, notifications and error messages name the site of a link at most.

## Architecture: hexagonal

The **core** decides; **adapters** touch the world; a **port** is the interface
between them, owned by the core.

| | Core | Port | Adapters |
|---|---|---|---|
| Desktop agent | `src/lib.rs`, `src/outgoing.rs` | `Desktop` | `ThisComputer` in `src/main.rs`; `FakeDesktop` in tests |
| Android app | `Sending.kt`, `Receiving.kt` | `Phone` | `ReceiveService`; the stand-in phone in tests |

- A decision (is this a link, is this sender allowed, what to tell the person)
  lives in the core and is tested there.
- A call to the operating system, a framework or a UI toolkit lives in an
  adapter, which decides nothing.
- A new platform (Windows, iOS) or capability (tray icon, config file, launch
  at login) arrives as a new adapter, or as a new method on a port when the
  core needs something new from the world.
- Dependencies point inwards: the core never imports an adapter, `android.*`,
  or a windowing, clipboard or notification crate.

The code predates this rule in places. Follow the rule in what you write, and
report a gap you find instead of copying it.

## Tests

Tests go through the two agreed seams, with real sockets on localhost:

- **Incoming**: the HTTP API with a fake behind the port (`tests/send.rs`,
  `ReceivingTest.kt`).
- **Outgoing**: a send against a stand-in device (`tests/outgoing.rs`,
  `SendToComputerTest.kt`).

A test states what a person or a device observes, in a name that reads as a
sentence. Behaviour that the seams cannot reach is a sign that a decision sits
in an adapter: move it into the core, then test it there.

## Safety on the owner's machine

Verify with tests, not by running the desktop agent: a successful send opens
the owner's browser or overwrites their clipboard, and an agent may already be
listening on port 7777.

## Words

computer, phone, device, sender, send, delivery; a computer **opens** a link, a
phone **offers** one. Use these in code, tests and messages.
