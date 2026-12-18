import CryptoKit
import Foundation
import Network
import PhonePasteCore

let bonjourType = "_phonepaste._tcp"

/// The port paired devices connect to, on every device.
private let devicePort: NWEndpoint.Port = 7778

/// Remembers where the computer was last on the Wi-Fi, and where it is on the
/// tailnet, as text.
public protocol LastSeen: Sendable {
    var address: String? { get nonmutating set }
    var tailscaleAddress: String? { get nonmutating set }
}

/// The local network as the operating system reaches it.
public struct NeighbourhoodOverTLS<Memory: LastSeen>: Neighbourhood {
    private let identity: Identity
    private let lastSeen: Memory

    public init(identity: Identity, lastSeen: Memory) {
        self.identity = identity
        self.lastSeen = lastSeen
    }

    public var me: Fingerprint { identity.fingerprint }

    public var computersAddress: String? {
        get { lastSeen.tailscaleAddress }
        nonmutating set { lastSeen.tailscaleAddress = newValue }
    }

    public func isOnLocalNetwork() async -> Bool {
        // What is left is Wi-Fi or a cable; a VPN counts as "other".
        let monitor = NWPathMonitor(prohibitedInterfaceTypes: [.cellular, .other])
        for await path in monitor { return path.status == .satisfied }
        return false
    }

    public func post(
        _ content: String, path: String, to place: Place, expecting expected: Fingerprint?, patience: Double
    ) async throws(Undelivered) -> Reply {
        guard let endpoint = endpoint(for: place), let identity = identity.forTLS() else { throw .outOfReach }
        let request = TLSRequest(to: endpoint, as: identity, expecting: expected, patience: patience)
        let reply = try await request.post(content, path: path)
        if expected != nil, !place.isOnTailnet, case .hostPort(let host, let port) = request.address {
            lastSeen.address = "\(port) \(host)"
        }
        return reply
    }

    public func sha256(_ bytes: [UInt8]) -> [UInt8] { Array(SHA256.hash(data: bytes)) }

    public func random() -> [UInt8] {
        var generator = SystemRandomNumberGenerator()
        return (0..<32).map { _ in UInt8.random(in: .min ... .max, using: &generator) }
    }

    public func pause() async { try? await Task.sleep(for: .seconds(1)) }

    private func endpoint(for place: Place) -> NWEndpoint? {
        switch place {
        case .named(let name): return .service(name: name, type: bonjourType, domain: "local.", interface: nil)
        case .tailscale(let address): return .hostPort(host: NWEndpoint.Host(address), port: devicePort)
        case .lastSeen:
            let parts = lastSeen.address?.split(separator: " ", maxSplits: 1) ?? []
            guard parts.count == 2, let port = NWEndpoint.Port(String(parts[0])) else { return nil }
            return .hostPort(host: NWEndpoint.Host(String(parts[1])), port: port)
        }
    }
}

extension Place {
    fileprivate var isOnTailnet: Bool { if case .tailscale = self { true } else { false } }
}
