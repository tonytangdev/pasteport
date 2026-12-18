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

## Pairing

Only while "Add a device" is open on the computer, for one phone at a time.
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

    commitment = SHA-256("pasteport commitment 1" ‖ computer ‖ phone ‖ Nc)
    code       = SHA-256("pasteport code 1" ‖ computer ‖ phone ‖ Nc ‖ Np)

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

Bonjour, `_pasteport._tcp`, on Wi-Fi and Ethernet only.

- While "Add a device" is open: the computer's name, with `pair=1`.
- Otherwise: a random identifier, handed over while pairing. It never changes,
  so someone who sees it on two networks can tell it is the same computer.

`protocol/pairing.txt` has examples that all three test suites check.
