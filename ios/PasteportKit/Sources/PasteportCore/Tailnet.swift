/// What the core needs from the network to send something.
public protocol Tailnet: Sendable {
    /// Every address `name` has, on the tailnet or not: the core decides which count.
    func addresses(of name: String) async throws(Unreachable) -> [IPv4Address]

    /// Posts `content` as plain text to `/send` on the device at `endpoint`.
    func post(_ content: String, to endpoint: Endpoint) async throws(Unreachable) -> Reply
}

/// Carries no detail on purpose: the system's own error text can quote what was sent.
public struct Unreachable: Error {
    public init() {}
}

public struct Endpoint: Hashable, Sendable {
    public let address: IPv4Address
    public let port: UInt16

    public init(address: IPv4Address, port: UInt16) {
        self.address = address
        self.port = port
    }
}

public struct Reply: Sendable {
    public let status: Int
    public let body: String

    public init(status: Int, body: String) {
        self.status = status
        self.body = body
    }
}
