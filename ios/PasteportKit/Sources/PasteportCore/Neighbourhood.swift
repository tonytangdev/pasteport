/// What the core needs from the network, and from the mathematics it may not import.
public protocol Neighbourhood: Sendable {
    /// This device's own certificate.
    var me: Fingerprint { get }

    /// Posts `content` as plain text over TLS, as `me`. With `expected`, not a
    /// byte of it leaves before the other side has proved to be that device.
    func post(_ content: String, path: String, to place: Place, expecting expected: Fingerprint?)
        async throws(Undelivered) -> Reply

    func sha256(_ bytes: [UInt8]) -> [UInt8]
    /// 32 bytes that nobody can guess.
    func random() -> [UInt8]
    /// Waits a moment before asking again.
    func pause() async
}

public enum Place: Hashable, Sendable {
    /// Where the computer was last, which is quicker to try than to search.
    case lastSeen
    /// Whoever announces itself under this name on the Wi-Fi.
    case named(String)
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

    public init(status: Int, body: String, from: Fingerprint) {
        self.status = status
        self.body = body
        self.from = from
    }

    /// A line of the body, empty when the other side sent fewer.
    func line(_ index: Int) -> String {
        let lines = body.split(whereSeparator: \.isNewline)
        return lines.indices.contains(index) ? String(lines[index]) : ""
    }
}
