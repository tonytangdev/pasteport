import CryptoKit
import Foundation
import Network
import PhonePasteAdapters
import PhonePasteCore

/// A computer on localhost that speaks TLS as `identity`, and answers what the test says.
actor StandInComputer {
    struct Received: Equatable {
        let path: String
        let contentType: String?
        let body: String
        let from: Fingerprint?
    }

    typealias Answer = @Sendable (_ path: String) -> (status: Int, body: String)?

    private(set) var received: [Received] = []
    nonisolated let port: UInt16
    private let listener: NWListener
    private let answer: Answer
    private let tailscale: String?

    /// An answer of nil hangs up instead.
    init(as identity: Identity, tailscale: String? = nil, answer: @escaping Answer) async throws {
        let tls = NWProtocolTLS.Options()
        let options = tls.securityProtocolOptions
        guard let me = identity.forTLS() else { throw NWError.posix(.EINVAL) }
        sec_protocol_options_set_local_identity(options, me)
        sec_protocol_options_set_min_tls_protocol_version(options, .TLSv13)
        sec_protocol_options_set_peer_authentication_required(options, true)
        sec_protocol_options_set_verify_block(options, { _, _, done in done(true) }, .global())
        let parameters = NWParameters(tls: tls)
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
        self.answer = answer
        self.tailscale = tailscale
        Task { [weak self] in
            for await connection in connections { try? await self?.serve(connection) }
        }
    }

    init(as identity: Identity, status: Int, reply: String, tailscale: String? = nil) async throws {
        try await self.init(as: identity, tailscale: tailscale) { _ in (status, reply) }
    }

    deinit { listener.cancel() }

    private func serve(_ connection: NWConnection) async throws {
        connection.start(queue: .global())
        var data = Data()
        while true {
            data += try await connection.nextBytes()
            guard let request = Self.parse(data, from: connection.caller) else { continue }
            received.append(request)
            guard let (status, body) = answer(request.path) else { return connection.cancel() }
            let told = tailscale.map { "\(tailscaleHeader): \($0)\r\n" } ?? ""
            let head =
                "HTTP/1.1 \(status) Reply\r\n\(told)Content-Length: \(body.utf8.count)\r\nConnection: close\r\n\r\n"
            connection.send(
                content: Data((head + body).utf8), contentContext: .finalMessage, completion: .idempotent)
            return
        }
    }

    /// Nil until the whole request has arrived.
    private static func parse(_ data: Data, from caller: Fingerprint?) -> Received? {
        guard let end = data.firstRange(of: Data("\r\n\r\n".utf8)) else { return nil }
        let lines = String(decoding: data[..<end.lowerBound], as: UTF8.self).components(separatedBy: "\r\n")
        func header(_ name: String) -> String? {
            lines.first { $0.lowercased().hasPrefix(name + ":") }
                .map { $0.dropFirst(name.count + 1).trimmingCharacters(in: .whitespaces) }
        }
        let body = data[end.upperBound...]
        guard body.count >= Int(header("content-length") ?? "0") ?? 0 else { return nil }
        return Received(
            path: lines[0].components(separatedBy: " ")[1], contentType: header("content-type"),
            body: String(decoding: body, as: UTF8.self), from: caller)
    }
}

extension NWConnection {
    fileprivate var caller: Fingerprint? {
        guard let tls = metadata(definition: NWProtocolTLS.definition) as? NWProtocolTLS.Metadata else { return nil }
        var fingerprint: Fingerprint?
        sec_protocol_metadata_access_peer_certificate_chain(tls.securityProtocolMetadata) { certificate in
            let data = SecCertificateCopyData(sec_certificate_copy_ref(certificate).takeRetainedValue()) as Data
            fingerprint = fingerprint ?? Fingerprint(bytes: Array(SHA256.hash(data: data)))
        }
        return fingerprint
    }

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
