/// What asking the computer for its clipboard led to. iOS lets no app listen in
/// the background, so the computer keeps what it sends until this device asks.
public enum Arrival: Equatable, Sendable {
    /// The computer is there, and has sent nothing. `key` is the last one of the
    /// keys that send here, if the computer said so.
    case nothing(key: String?)
    /// To be copied.
    case text(String)
    /// To be offered, not opened. Only the site may be shown: the rest can carry
    /// a sign-in token.
    case link(String, site: String)
    case failed(Problem)

    /// What happened, in a few words; empty when nothing did.
    public var title: String {
        switch self {
        case .nothing: ""
        case .text: "Copied from your computer"
        case .link: "Link from your computer"
        case .failed(.someoneElse): "This is not your computer"
        case .failed(let problem): problem.title
        }
    }

    /// What to do next.
    public var advice: String {
        switch self {
        case .nothing: ""
        case .text: "Ready to paste in any app"
        case .link(_, let site): site
        case .failed(.cutOff): "If something was on its way, send it again from your computer"
        case .failed(let problem): problem.advice
        }
    }

    /// Whether the computer sent something.
    public var isHere: Bool {
        switch self {
        case .text, .link: true
        case .nothing, .failed: false
        }
    }
}

/// Asks `computer` for what it has sent, again and again until the task ends.
public func keepAsking(
    _ computer: PairedComputer, over neighbourhood: some Neighbourhood,
    tell: @MainActor (Arrival) async -> Void
) async {
    var hasMissed = false
    while !Task.isCancelled {
        let arrival = await ask(computer, over: neighbourhood)
        if case .failed(let problem) = arrival {
            // Once proves little: the Wi-Fi may still be waking up with the device.
            // Nor does it after the end, when the device was put away halfway.
            if !Task.isCancelled, hasMissed || problem.needsPairing { await tell(arrival) }
            hasMissed = true
        } else {
            // Also after the end: the computer has given it away.
            await tell(arrival)
            hasMissed = false
        }
        await neighbourhood.pause()
    }
}

private func ask(_ computer: PairedComputer, over neighbourhood: some Neighbourhood) async -> Arrival {
    do throws(Problem) {
        let reply = try await post("", path: "/collect", to: computer, over: neighbourhood)
        switch reply.status {
        case 200: return arrival(in: reply.body)
        case 403: return .failed(.forgotten)
        // The computer is too old to send to this device.
        default: return .nothing(key: nil)
        }
    } catch {
        return .failed(error)
    }
}

/// The first line says what the rest is, so that only the computer decides
/// what counts as a link.
private func arrival(in body: String) -> Arrival {
    guard let end = body.firstIndex(of: "\n") else { return .nothing(key: nil) }
    let content = String(body[body.index(after: end)...])
    let kind = body[..<end].split(separator: " ", maxSplits: 1)
    if kind.first == "nothing" {
        // It is shown as it is, so no more than a key is taken.
        return .nothing(key: kind.dropFirst().first.map(String.init).flatMap { $0.count == 1 ? $0 : nil })
    }
    // Whatever the computer says, nothing but a web page is ever opened.
    guard kind.count == 2, kind[0] == "link", content.hasPrefix("https://") || content.hasPrefix("http://") else {
        return .text(content)
    }
    return .link(content, site: String(kind[1]))
}
