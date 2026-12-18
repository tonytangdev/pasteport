import PhonePasteAdapters
import PhonePasteCore
import Synchronization

/// A network where each place leads to a port on localhost, over the same TLS
/// the app uses. Elsewhere there is nobody.
final class StandInNeighbourhood: Neighbourhood {
    private struct Localhost: LastSeen {
        let port: UInt16
        var address: String? {
            get { "\(port) 127.0.0.1" }
            nonmutating set {}
        }
        var tailscaleAddress: String? {
            get { nil }
            nonmutating set {}
        }
    }

    private struct State {
        var address: String?
        var tried: [Place] = []
    }

    private let identity: Identity
    private let places: [Place: UInt16]
    private let hasWifi: Bool
    private let state: Mutex<State>

    init(identity: Identity, places: [Place: UInt16], computersAddress: String? = nil, hasWifi: Bool = true) {
        self.identity = identity
        self.places = places
        self.hasWifi = hasWifi
        state = Mutex(State(address: computersAddress))
    }

    var me: Fingerprint { identity.fingerprint }
    var tried: [Place] { state.withLock { $0.tried } }

    var computersAddress: String? {
        get { state.withLock { $0.address } }
        set { state.withLock { $0.address = newValue } }
    }

    func isOnLocalNetwork() async -> Bool { hasWifi }

    func post(
        _ content: String, path: String, to place: Place, expecting expected: Fingerprint?, patience: Double
    ) async throws(Undelivered) -> Reply {
        state.withLock { $0.tried.append(place) }
        guard let port = places[place] else { throw .outOfReach }
        return try await network(port).post(
            content, path: path, to: .lastSeen, expecting: expected, patience: patience)
    }

    func sha256(_ bytes: [UInt8]) -> [UInt8] { network(0).sha256(bytes) }
    func random() -> [UInt8] { Array(repeating: 9, count: 32) }
    func pause() async {}

    private func network(_ port: UInt16) -> NeighbourhoodOverTLS<Localhost> {
        NeighbourhoodOverTLS(identity: identity, lastSeen: Localhost(port: port))
    }
}
