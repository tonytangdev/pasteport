/// Paired devices tell each other their address in this header: see `protocol/pairing.md`.
public let tailscaleHeader = "PhonePaste-Tailscale"

/// The address the computer says it has, if Tailscale could have assigned it (100.64.0.0/10).
func toldAddress(_ told: String?) -> String? {
    let parts = (told ?? "").split(separator: ".", omittingEmptySubsequences: false)
    let bytes = parts.compactMap { UInt8($0) }
    guard parts.count == 4, bytes.count == 4, bytes[0] == 100, bytes[1] & 0b1100_0000 == 64 else { return nil }
    return bytes.map(String.init).joined(separator: ".")
}

/// The computer whose Tailscale name or address somebody typed, found with
/// `lookUp`; nil if that leads nowhere on the tailnet.
public func tailnetPlace(typed: String, lookUp: (String) async -> [String]) async -> Place? {
    let name = String(typed.filter { !$0.isWhitespace })
    guard !name.isEmpty else { return nil }
    return await lookUp(name).lazy.compactMap(toldAddress).first.map(Place.tailscale)
}
