import Foundation
import Network

/// A computer on localhost that answers every send the same way.
actor StandInComputer {
    struct Received: Equatable {
        let requestLine: String
        let contentType: String?
        let body: String
    }

    private(set) var received: [Received] = []
    nonisolated let port: UInt16
    private let listener: NWListener

    init(status: Int, reply: String) async throws {
        let parameters = NWParameters.tcp
        parameters.requiredLocalEndpoint = .hostPort(host: "127.0.0.1", port: .any)
        let listener = try NWListener(using: parameters)
        let (connections, accept) = AsyncStream.makeStream(of: NWConnection.self)
        listener.newConnectionHandler = { accept.yield($0) }
        port = try await withCheckedThrowingContinuation { continuation in
            listener.stateUpdateHandler = { state in
                switch state {
                case .ready:
                    listener.stateUpdateHandler = nil
                    continuation.resume(returning: listener.port?.rawValue ?? 0)
                case .failed(let error):
                    listener.stateUpdateHandler = nil
                    continuation.resume(throwing: error)
                default: break
                }
            }
            listener.start(queue: .global())
        }
        self.listener = listener
        Task { [weak self] in
            for await connection in connections { try? await self?.answer(connection, status: status, reply: reply) }
        }
    }

    deinit { listener.cancel() }

    private func answer(_ connection: NWConnection, status: Int, reply: String) async throws {
        connection.start(queue: .global())
        var data = Data()
        while true {
            data += try await connection.nextBytes()
            if let request = Self.parse(data) {
                received.append(request)
                break
            }
        }
        let head = "HTTP/1.1 \(status) Reply\r\nContent-Length: \(reply.utf8.count)\r\nConnection: close\r\n\r\n"
        connection.send(content: Data((head + reply).utf8), completion: .idempotent)
    }

    /// Nil until the whole request has arrived.
    private static func parse(_ data: Data) -> Received? {
        guard let end = data.firstRange(of: Data("\r\n\r\n".utf8)) else { return nil }
        let lines = String(decoding: data[..<end.lowerBound], as: UTF8.self).components(separatedBy: "\r\n")
        func header(_ name: String) -> String? {
            lines.first { $0.lowercased().hasPrefix(name + ":") }
                .map { $0.dropFirst(name.count + 1).trimmingCharacters(in: .whitespaces) }
        }
        let body = data[end.upperBound...]
        guard body.count >= Int(header("content-length") ?? "0") ?? 0 else { return nil }
        return Received(
            requestLine: lines[0], contentType: header("content-type"), body: String(decoding: body, as: UTF8.self))
    }
}

extension NWConnection {
    fileprivate func nextBytes() async throws -> Data {
        try await withCheckedThrowingContinuation { continuation in
            receive(minimumIncompleteLength: 1, maximumLength: 65_536) { data, _, _, error in
                if let data {
                    continuation.resume(returning: data)
                } else {
                    continuation.resume(throwing: error ?? .posix(.ECONNRESET))
                }
            }
        }
    }
}
