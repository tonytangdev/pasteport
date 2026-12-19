/// Less than usual: on somebody else's Wi-Fi this is all spent before Tailscale is tried.
private let lastSeenBeforeTailscale = 1.0
private let searchBeforeTailscale = 2.0

/// Sends a link or a piece of text to `computer`, on the Wi-Fi or else over Tailscale.
public func send(
    _ content: String, to computer: PairedComputer?, over neighbourhood: some Neighbourhood
) async -> Delivery {
    guard let computer else { return .failed(.notPaired) }
    guard !content.allSatisfy(\.isWhitespace) else { return .failed(.nothingToSend) }

    do throws(Problem) {
        return delivery(for: try await post(content, path: "/send", to: computer, over: neighbourhood))
    } catch {
        return .failed(error)
    }
}

/// Posts to `computer` wherever it is, on the Wi-Fi or else over Tailscale.
func post(
    _ content: String, path: String, to computer: PairedComputer, over neighbourhood: some Neighbourhood
) async throws(Problem) -> Reply {
    var problem = Problem.outOfReach
    for (place, patience) in await routes(to: computer, over: neighbourhood) {
        do {
            let reply = try await neighbourhood.post(
                content, path: path, to: place, expecting: computer.fingerprint, patience: patience)
            neighbourhood.hear(reply.tailscale)
            return reply
        } catch {
            switch error {
            case .outOfReach: break
            // Where it was last, this only means that addresses have moved on.
            case .someoneElse: if place != .lastSeen { problem = .someoneElse }
            // It may have arrived, so it is never sent again: a link would open twice.
            case .cutOff: throw .cutOff
            }
        }
    }
    throw problem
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
    case (403, _): .failed(.forgotten)
    default: .failed(.unusable)
    }
}
