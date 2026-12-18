/// Sends a link or a piece of text to `computer`.
public func send(
    _ content: String, to computer: PairedComputer?, over neighbourhood: some Neighbourhood
) async -> Delivery {
    guard let computer else { return .failed("Open pasteport and pair it with your computer first") }
    guard !content.allSatisfy(\.isWhitespace) else { return .failed("Nothing to send") }

    var problem = Undelivered.outOfReach
    for place in [Place.lastSeen, .named(computer.identifier)] {
        do {
            let reply = try await neighbourhood.post(
                content, path: "/send", to: place, expecting: computer.fingerprint)
            return delivery(for: reply)
        } catch {
            problem = error
        }
        // It may have arrived, so it is never sent again: a link would open twice.
        if problem == .cutOff { break }
    }
    return .failed(reason(for: problem))
}

/// Picks what to send when an app offers several things at once. Many share a
/// page as its link and its title; the link is the one worth opening.
public func whatToSend(links: [String], texts: [String]) -> String {
    links.first ?? texts.first ?? ""
}

private func delivery(for reply: Reply) -> Delivery {
    switch (reply.status, reply.line(0)) {
    case (200, "opened"): .opened
    case (200, _): .copied
    case (403, _): .failed("Your computer no longer knows this device. Pair with it again")
    default: .failed("Your computer received it but could not use it")
    }
}

private func reason(for problem: Undelivered) -> String {
    switch problem {
    case .outOfReach: "Could not reach your computer. Is it on the same Wi-Fi, with pasteport running?"
    case .someoneElse:
        "Nothing was sent: what answered is not the computer you paired with. Pair with your computer again"
    case .cutOff: "The connection broke. Check on your computer whether it arrived"
    }
}
