import Foundation
import PasteportCore

/// The tailnet as the operating system reaches it.
public struct TailnetOverHTTP: Tailnet {
    private static let timeoutSeconds: TimeInterval = 4

    private let session: URLSession

    public init() {
        // Ephemeral, so nothing that is sent is cached on disk.
        let configuration = URLSessionConfiguration.ephemeral
        configuration.timeoutIntervalForRequest = Self.timeoutSeconds
        // A proxy set for the web must not see what is sent: it goes device to device.
        configuration.connectionProxyDictionary = [:]
        session = URLSession(configuration: configuration)
    }

    public func addresses(of name: String) async throws(Unreachable) -> [IPv4Address] {
        // The system's lookup blocks, which would stall Swift's own small pool of threads.
        let found = await withCheckedContinuation { continuation in
            DispatchQueue.global(qos: .userInitiated).async { continuation.resume(returning: lookUp(name)) }
        }
        guard let found else { throw Unreachable() }
        return found
    }

    public func post(_ content: String, to endpoint: Endpoint) async throws(Unreachable) -> Reply {
        guard let url = URL(string: "http://\(endpoint.address):\(endpoint.port)/send") else { throw Unreachable() }
        var request = URLRequest(url: url)
        request.httpMethod = "POST"
        request.setValue("text/plain; charset=utf-8", forHTTPHeaderField: "Content-Type")
        request.httpBody = Data(content.utf8)
        do {
            let (body, response) = try await session.data(for: request)
            guard let response = response as? HTTPURLResponse else { throw Unreachable() }
            return Reply(status: response.statusCode, body: String(decoding: body, as: UTF8.self))
        } catch {
            throw Unreachable()
        }
    }
}

private func lookUp(_ name: String) -> [IPv4Address]? {
    var hints = addrinfo()
    hints.ai_family = AF_INET
    hints.ai_socktype = SOCK_STREAM
    var first: UnsafeMutablePointer<addrinfo>?
    guard getaddrinfo(name, nil, &hints, &first) == 0 else { return nil }
    defer { freeaddrinfo(first) }
    return sequence(first: first) { $0?.pointee.ai_next }.compactMap { entry in
        guard let entry = entry?.pointee else { return nil }
        var text = [CChar](repeating: 0, count: Int(NI_MAXHOST))
        let length = socklen_t(text.count)
        guard getnameinfo(entry.ai_addr, entry.ai_addrlen, &text, length, nil, 0, NI_NUMERICHOST) == 0 else {
            return nil
        }
        return IPv4Address(String(decoding: text.prefix { $0 != 0 }.map(UInt8.init(bitPattern:)), as: UTF8.self))
    }
}
