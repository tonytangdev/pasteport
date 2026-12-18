/// What the core needs from the network, and from the mathematics it may not import.
public protocol Neighbourhood: Sendable {
    /// This device's own certificate.
    var me: Fingerprint { get }

    /// Posts `content` as plain text over TLS, as `me`. With `expected`, not a
    /// byte of it leaves before the other side has proved to be that device.
    /// `patience` is the seconds to wait for that, not for the reply.
    func post(
        _ content: String, path: String, to place: Place, expecting expected: Fingerprint?, patience: Double
    ) async throws(Undelivered) -> Reply

    /// Whether there is a local network to look on, rather than mobile data only.
    func isOnLocalNetwork() async -> Bool
    /// Where the computer last said it is when away, kept between two runs.
    var computersAddress: String? { get nonmutating set }

    func sha256(_ bytes: [UInt8]) -> [UInt8]
    /// 32 bytes that nobody can guess.
    func random() -> [UInt8]
    /// Waits a moment before asking again.
    func pause() async
}

public enum Place: Hashable, Sendable {
    /// Where the computer was last on the Wi-Fi, which is quicker to try than to search.
    case lastSeen
    /// Whoever announces itself under this name on the Wi-Fi.
    case named(String)
    /// At this address on the tailnet.
    case tailscale(String)
}

/// Carries no detail on purpose: the system's own error text can quote what was sent.
public enum Undelivered: Error {
    case outOfReach
    case someoneElse
    /// The content left, and nothing came back: it may have arrived.
    case cutOff
}

public struct Reply: Sendable {
    public let status: Int
    public let body: String
    public let from: Fingerprint
    /// What the other side says of its Tailscale address, as it came.
    let tailscale: String?

    public init(status: Int, body: String, from: Fingerprint, tailscale: String?) {
        self.status = status
        self.body = body
        self.from = from
        self.tailscale = tailscale
    }

    /// A line of the body, empty when the other side sent fewer.
    func line(_ index: Int) -> String {
        let lines = body.split(whereSeparator: \.isNewline)
        return lines.indices.contains(index) ? String(lines[index]) : ""
    }
}

/// Seconds to wait when there is nothing better to do with them.
let usualPatience = 4.0

extension Neighbourhood {
    func post(_ content: String, path: String, to place: Place, expecting expected: Fingerprint?)
        async throws(Undelivered) -> Reply
    {
        try await post(content, path: path, to: place, expecting: expected, patience: usualPatience)
    }

    /// Keeps the address the computer says it has. The last one stays when it says none.
    func hear(_ told: String?) {
        if let address = toldAddress(told) { computersAddress = address }
    }
}
