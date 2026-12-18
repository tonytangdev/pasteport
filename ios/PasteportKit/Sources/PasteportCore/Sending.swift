/// Less than usual: on somebody else's Wi-Fi this is all spent before Tailscale is tried.
private let lastSeenBeforeTailscale = 1.0
private let searchBeforeTailscale = 2.0

/// Sends a link or a piece of text to `computer`, on the Wi-Fi or else over Tailscale.
public func send(
    _ content: String, to computer: PairedComputer?, over neighbourhood: some Neighbourhood
) async -> Delivery {
    guard let computer else { return .failed("Open pasteport and pair it with your computer first") }
    guard !content.allSatisfy(\.isWhitespace) else { return .failed("Nothing to send") }

    var problem = Undelivered.outOfReach
    for (place, patience) in await routes(to: computer, over: neighbourhood) {
        do {
            let reply = try await neighbourhood.post(
                content, path: "/send", to: place, expecting: computer.fingerprint, patience: patience)
            neighbourhood.hear(reply.tailscale)
            return delivery(for: reply)
        } catch {
            switch error {
            case .outOfReach: break
            // Where it was last, this only means that addresses have moved on.
            case .someoneElse: if place != .lastSeen { problem = .someoneElse }
            // It may have arrived, so it is never sent again: a link would open twice.
            case .cutOff: return .failed(reason(for: .cutOff))
            }
        }
    }
    return .failed(reason(for: problem))
}

private func routes(
    to computer: PairedComputer, over neighbourhood: some Neighbourhood
) async -> [(Place, patience: Double)] {
    let nearby = Place.named(computer.identifier)
    guard let address = neighbourhood.computersAddress else {
        return [(.lastSeen, usualPatience), (nearby, usualPatience)]
    }
    let away = (Place.tailscale(address), patience: usualPatience)
    guard await neighbourhood.isOnLocalNetwork() else { return [away] }
    return [(.lastSeen, lastSeenBeforeTailscale), (nearby, searchBeforeTailscale), away]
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
    case .outOfReach:
        "Could not reach your computer. Is pasteport running there, on the same Wi-Fi or with Tailscale on both?"
    case .someoneElse:
        "Nothing was sent: what answered is not the computer you paired with. Pair with your computer again"
    case .cutOff: "The connection broke. Check on your computer whether it arrived"
    }
}
