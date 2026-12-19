# Google Play listing

What the Play Console asks for, ready to paste. `icon.png` and `feature.png` are the
pictures it wants next to the screenshots; both are drawn from the app's icon.

## Store listing

- Name: PhonePaste
- Category: Tools. Free, no ads.
- Privacy policy: https://tonytang.dev/privacy/
- Website: https://tonytang.dev/phonepaste/

Short description (80 characters at most):

> Send links and text between your phone and your computer. No account, no server.

Full description:

> Share a link from your phone and it opens in your computer's browser. Share text and
> it is on the computer's clipboard, ready to paste.
>
> PhonePaste needs its free companion app on your Mac: tonytang.dev/phonepaste
>
> FROM THE PHONE
> • Share a link or text from any app and pick PhonePaste
> • Send the clipboard from the app, or from a Quick Settings tile
>
> FROM THE COMPUTER
> • One shortcut sends the clipboard to your phone
> • Text lands on the phone's clipboard; a link arrives as a notification you can tap
>
> PRIVATE
> • No account and no server: devices talk to each other directly
> • Pair once, by comparing a six-digit code on both screens
> • Everything between paired devices is encrypted
> • Copied text is never shown in a notification
>
> Works on your Wi-Fi. With Tailscale on both devices, it works from anywhere.
>
> To receive from your computer, PhonePaste keeps listening in the background, and shows
> a permanent notification while it does. PhonePaste is open source.

## App content

- **App access**: all of it is available without an account. Tell the reviewer that
  sending needs the Mac app, where to download it, and that both must be on the same Wi-Fi.
- **Data safety**: collects nothing, shares nothing. What is sent is encrypted from one
  of the person's devices to the other, and no one in between can read it.
- **Foreground service**, type *connected device*:
  - What it does: keeps a connection open for the person's own paired computer, so that
    the link or text they send from it arrives while the app is closed.
  - If it is deferred or interrupted: the computer cannot reach the phone, and what was
    just sent does not arrive.
  - Video: pair the phone, leave the app, show the "Listening for your computer"
    notification, then send a link and a text from the computer and show them arrive.
    Use made-up text, and a device name that gives nobody away.
