/// Sends a link or a piece of text to `computer`.
public func send(_ content: String, to computer: Computer, over tailnet: some Tailnet) async -> Delivery {
    guard computer.isChosen else { return .failed("Open pasteport and enter your computer's address first") }
    guard let location = computer.location else { return .failed("That computer address does not look right") }
    guard !content.allSatisfy(\.isWhitespace) else { return .failed("Nothing to send") }

    do {
        let candidates =
            if let address = IPv4Address(location.host) { [address] } else {
                try await tailnet.addresses(of: location.host)
            }
        // Plain HTTP is private only inside the tailnet, so nothing is sent
        // outside it, not even to an address typed by hand.
        guard let address = candidates.first(where: \.isInTailscaleRange) else {
            return .failed("That computer is not on your tailnet. Is Tailscale on?")
        }
        return delivery(for: try await tailnet.post(content, to: Endpoint(address: address, port: location.port)))
    } catch {
        return .failed("Could not reach your computer. Is Tailscale on, and pasteport running there?")
    }
}

/// Picks what to send when an app offers several things at once. Many share a
/// page as its link and its title; the link is the one worth opening.
public func whatToSend(links: [String], texts: [String]) -> String {
    links.first ?? texts.first ?? ""
}

private func delivery(for reply: Reply) -> Delivery {
    switch (reply.status, reply.body) {
    case (200, "opened"): .opened
    case (200, _): .copied
    case (403, _): .failed("That computer does not allow this device to send to it")
    default: .failed("Your computer received it but could not use it")
    }
}
