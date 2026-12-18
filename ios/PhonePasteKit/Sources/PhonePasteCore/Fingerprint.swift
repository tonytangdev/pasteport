/// Who a device is: the SHA-256 of its certificate, and nothing else.
public struct Fingerprint: Hashable, Sendable {
    let bytes: [UInt8]

    public init(bytes: [UInt8]) {
        self.bytes = bytes
    }

    public init?(hex: String) {
        guard let bytes = bytesFrom(hex: hex) else { return nil }
        self.bytes = bytes
    }

    public var hex: String { hexFrom(bytes) }
}

/// The computer this device is paired with. Its name is for showing only.
public struct PairedComputer: Equatable, Sendable {
    public let fingerprint: Fingerprint
    public let name: String
    /// What it answers to on the Wi-Fi.
    public let identifier: String

    public init(fingerprint: Fingerprint, name: String, identifier: String) {
        self.fingerprint = fingerprint
        self.name = name
        self.identifier = identifier
    }
}

public func hexFrom(_ bytes: [UInt8]) -> String {
    bytes.map { ($0 < 16 ? "0" : "") + String($0, radix: 16) }.joined()
}

/// Nil unless it is exactly 32 bytes, which everything in the agreement is.
public func bytesFrom(hex: String) -> [UInt8]? {
    let digits = hex.compactMap(\.hexDigitValue)
    guard digits.count == 64, hex.count == 64 else { return nil }
    return stride(from: 0, to: 64, by: 2).map { UInt8(digits[$0] * 16 + digits[$0 + 1]) }
}
