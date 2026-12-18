import PasteportAdapters
import PasteportCore

/// A network where each place leads to a port on localhost, over the same TLS
/// the app uses. Elsewhere there is nobody.
struct StandInNeighbourhood: Neighbourhood {
    private struct Localhost: LastSeen {
        let port: UInt16
        var address: String? {
            get { "\(port) 127.0.0.1" }
            nonmutating set {}
        }
    }

    let identity: Identity
    var places: [Place: UInt16]

    var me: Fingerprint { identity.fingerprint }

    func post(_ content: String, path: String, to place: Place, expecting expected: Fingerprint?)
        async throws(Undelivered) -> Reply
    {
        guard let port = places[place] else { throw .outOfReach }
        return try await network(port).post(content, path: path, to: .lastSeen, expecting: expected)
    }

    func sha256(_ bytes: [UInt8]) -> [UInt8] { network(0).sha256(bytes) }
    func random() -> [UInt8] { Array(repeating: 9, count: 32) }
    func pause() async {}

    private func network(_ port: UInt16) -> NeighbourhoodOverTLS<Localhost> {
        NeighbourhoodOverTLS(identity: identity, lastSeen: Localhost(port: port))
    }
}
