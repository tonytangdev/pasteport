/// What a computer and a device that pair can both work out: see `protocol/pairing.md`.
public struct Transcript: Sendable {
    private let parties: [UInt8]
    private let sha256: @Sendable ([UInt8]) -> [UInt8]

    public init(computer: Fingerprint, device: Fingerprint, sha256: @escaping @Sendable ([UInt8]) -> [UInt8]) {
        parties = computer.bytes + device.bytes
        self.sha256 = sha256
    }

    public func commitment(to computersHalf: [UInt8]) -> [UInt8] {
        sha256(Array("phonepaste commitment 1".utf8) + parties + computersHalf)
    }

    /// Six digits, the same on both screens unless someone is in between.
    public func code(_ computersHalf: [UInt8], _ devicesHalf: [UInt8]) -> String {
        let hash = sha256(Array("phonepaste code 1".utf8) + parties + computersHalf + devicesHalf)
        let digits = String(hash.prefix(8).reduce(UInt64(0)) { $0 << 8 | UInt64($1) } % 1_000_000)
        return String(repeating: "0", count: 6 - digits.count) + digits
    }
}
