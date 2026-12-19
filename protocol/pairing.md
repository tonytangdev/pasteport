# Pairing and talking, agreed between the computer and the phone

Every device makes one P-256 key and one self-signed X.509 version 3
certificate, once. The SHA-256
of the certificate (its DER bytes) is the device's **fingerprint**, and the
fingerprint is the device: names, addresses and expiry dates prove nothing.

## Talking

TLS 1.3, with a certificate from both sides. Each side takes any certificate
whose key the other proves to hold, then compares the fingerprint:

- The sender compares before it sends a single byte of content. If it differs,
  it sends nothing and asks for a new pairing. It never accepts the new one.
- The receiver answers `403` to a fingerprint it has not paired with. Removing
  a device takes effect with its next request.

`POST /send` and its replies stay as `README.md` has them.

## Away from the Wi-Fi

Tailscale is optional. A device that has it tells the devices it is paired with
its address there, in one header:

    PhonePaste-Tailscale: 100.64.0.10

- It goes with every `/send` and `/pair/confirm`, and with every `200` reply to
  them and answer to `/collect`, so devices paired before this existed learn it from their next send.
  A device without Tailscale, or one that cannot receive, leaves it out.
- Only a paired device is believed, and only about itself. A reader ignores an
  address outside 100.64.0.0/10, and keeps the last one when there is none.
- An address is only a place to try: the fingerprint is compared there as
  anywhere else. The port is always 7778.

The sender tries the Wi-Fi first, then the Tailscale address. It goes on to the
next only while no content has left: after that the content may have arrived, and
it is never sent again. Someone else answering in one place does not rule out the
next, and is still sent nothing.

## Collecting

iOS lets no app listen in the background, so a device that cannot receive asks
for what was sent to it, about once a second while its app is open:

    POST /collect, with an empty body

| Reply | Meaning |
|---|---|
| `200` | The first line is `text`, or `link` and the site, and all that follows is what was sent. Or it is `nothing`, and the last of the keys that would send here, such as `V` or `2`. |
| `403` | The device is not paired. |

- The computer decides what counts as a link, by the same rule as for a `/send`.
  The device shows no more of it than the site, and opens nothing by itself.
- Only the device that something was sent to is given it, once. The computer keeps
  the last thing for each device, in memory, for five minutes.
- The first request tells the computer that this device can be sent to. Pairing
  stays as it is, so devices paired before this existed need not pair again.
- Every `200` carries the computer's Tailscale address, as above. The request
  tries the same places as a `/send`, and stops where its body has left.

## Pairing

Only while "Add a device" is open on the computer, for one phone at a time.
The phone finds the computer on the Wi-Fi, or, where the Wi-Fi hides devices from
each other, at the Tailscale name or address its person types. The rest is the
same either way, code included.

Both fingerprints come from the TLS connection, never from a message, and
the attempt belongs to them: each request comes from the same phone and
reaches the same computer, or the attempt is over.

```text
phone                                          computer
  POST /pair          its name            ->   picks 32 random bytes: Nc
                      commitment, name    <-   commitment to Nc
  POST /pair/reveal   Np, 32 random bytes ->
                      Nc                  <-
  checks Nc against the commitment
        both show the code; each person confirms on their own screen
  POST /pair/confirm, every second        ->   202 until its person answers
                      200, its identifier <-   remembers the phone
  remembers the computer
```

Every body is lines of plain text, and a reader ignores lines it does not know:

| Request | Body | Reply |
|---|---|---|
| `/pair` | the phone's name; its Wi-Fi identifier, empty if it cannot receive | the commitment; the computer's name |
| `/pair/reveal` | Np | Nc |
| `/pair/confirm` | empty | the computer's Wi-Fi identifier |

`403` means that pairing is closed or was refused, `409` that another phone is
busy pairing.

    commitment = SHA-256("phonepaste commitment 1" ‖ computer ‖ phone ‖ Nc)
    code       = SHA-256("phonepaste code 1" ‖ computer ‖ phone ‖ Nc ‖ Np)

`computer` and `phone` are fingerprints, 32 bytes each. The code shown is the
first 8 bytes of the hash, as a big-endian number, modulo 1,000,000, with
leading zeros. Bytes travel as lowercase hexadecimal.

Someone between the two has to use their own certificate, which changes the
code on at least one screen. The commitment is what stops them from trying
random bytes until both codes agree: the computer is bound to Nc before it sees
Np, and the phone picks Np before it sees Nc. One try in a million succeeds, and
each try needs both people to confirm.

- A commitment that does not match, a refusal on either screen, or two minutes
  without an answer ends the attempt. Nothing is remembered on either side.
- A name is shown to the person, so it is cut to 64 characters and loses its
  control characters. It is never used to recognise a device.

## Being found on the Wi-Fi

Bonjour, `_phonepaste._tcp`, on Wi-Fi and Ethernet only.

- While "Add a device" is open: the computer's name, with `pair=1`.
- Otherwise: a random identifier, handed over while pairing. It never changes,
  so someone who sees it on two networks can tell it is the same computer.

`protocol/pairing.txt` has examples that all three test suites check.
