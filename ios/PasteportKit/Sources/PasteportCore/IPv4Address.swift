public struct IPv4Address: Hashable, Sendable, CustomStringConvertible {
    private let bytes: [UInt8]

    public init?(_ text: String) {
        let parts = text.split(separator: ".", omittingEmptySubsequences: false)
        let bytes = parts.compactMap { UInt8($0) }
        guard parts.count == 4, bytes.count == 4 else { return nil }
        self.bytes = bytes
    }

    public var description: String { bytes.map(String.init).joined(separator: ".") }

    /// Whether Tailscale could have assigned this address (100.64.0.0/10). Some
    /// carrier networks share that range, so this does not prove it is on the tailnet.
    var isInTailscaleRange: Bool { bytes[0] == 100 && bytes[1] & 0b1100_0000 == 64 }
}
