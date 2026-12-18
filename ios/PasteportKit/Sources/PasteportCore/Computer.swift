/// The computer this device sends to, as the person entered it: a tailnet
/// name, an address, or a full link.
public struct Computer: Sendable {
    private static let defaultPort: UInt16 = 7777

    let isChosen: Bool
    /// Nil when what was entered could not be a computer at all.
    let location: (host: String, port: UInt16)?

    public init(entered: String) {
        let words = entered.split(whereSeparator: \.isWhitespace)
        isChosen = !words.isEmpty
        guard words.count == 1,
            let parts = words[0].trimmingPrefix("http://").prefix(while: { $0 != "/" })
                .wholeMatch(of: /([A-Za-z0-9.\-]+)(?::([0-9]{1,5}))?/)
        else {
            location = nil
            return
        }
        let port = parts.2.map { UInt16($0) } ?? Self.defaultPort
        location = port.flatMap { $0 == 0 ? nil : (String(parts.1), $0) }
    }
}
