import PasteportAdapters
import PasteportCore

/// A tailnet where every address leads to one port on localhost, over the same
/// HTTP the app uses. What the core lets through really arrives somewhere.
struct StandInTailnet: Tailnet {
    let port: UInt16
    var names: [String: [String]] = [:]

    func addresses(of name: String) async throws(Unreachable) -> [IPv4Address] {
        guard let addresses = names[name] else { throw Unreachable() }
        return addresses.compactMap(IPv4Address.init)
    }

    func post(_ content: String, to endpoint: Endpoint) async throws(Unreachable) -> Reply {
        guard let localhost = IPv4Address("127.0.0.1") else { throw Unreachable() }
        return try await TailnetOverHTTP().post(content, to: Endpoint(address: localhost, port: port))
    }
}

/// A tailnet that answers everything and remembers where it was asked to send.
actor RecordingTailnet: Tailnet {
    private(set) var endpoints: [Endpoint] = []

    func addresses(of name: String) async throws(Unreachable) -> [IPv4Address] {
        [IPv4Address("192.168.1.10"), IPv4Address("100.64.0.10")].compactMap(\.self)
    }

    func post(_ content: String, to endpoint: Endpoint) async throws(Unreachable) -> Reply {
        endpoints.append(endpoint)
        return Reply(status: 200, body: "copied")
    }
}
