import CryptoKit
import Foundation
import Network
import PhonePasteCore
import Synchronization

/// One request on a connection of its own.
final class TLSRequest: Sendable {
    private static let patienceForReply = 4.0
    /// What the computer sends is at most 1 MiB; the rest is for what comes before it.
    private static let longestReply = 1_048_576 + 8192
    private static let pieceOfReply = 65_536

    private struct Progress {
        var sent = false
        var waiting: CheckedContinuation<Result<Answer, Undelivered>, Never>?
    }

    private let connection: NWConnection
    private let patience: Double
    private let verdict = Verdict()
    private let progress = Mutex(Progress())
    private let queue = DispatchQueue(label: "phonepaste.request")

    var address: NWEndpoint? { connection.currentPath?.remoteEndpoint }

    /// `patience` is the seconds the other side has to prove who it is.
    init(to endpoint: NWEndpoint, as me: sec_identity_t, expecting expected: Fingerprint?, patience: Double) {
        self.patience = patience
        let tls = NWProtocolTLS.Options()
        let options = tls.securityProtocolOptions
        sec_protocol_options_set_min_tls_protocol_version(options, .TLSv13)
        sec_protocol_options_set_local_identity(options, me)
        sec_protocol_options_set_verify_block(
            options, { [verdict] _, trust, done in done(verdict.accepts(trust, expected)) }, queue)
        let parameters = NWParameters(tls: tls)
        // A proxy set for the web must not see what is sent: it goes device to device.
        parameters.preferNoProxies = true
        connection = NWConnection(to: endpoint, using: parameters)
    }

    func post(_ content: String, path: String) async throws(Undelivered) -> Reply {
        let body = Data(content.utf8)
        let head =
            "POST \(path) HTTP/1.1\r\nHost: phonepaste\r\nContent-Type: text/plain; charset=utf-8\r\n"
            + "Content-Length: \(body.count)\r\nConnection: close\r\n\r\n"
        let result = await withCheckedContinuation { continuation in
            progress.withLock { $0.waiting = continuation }
            connection.stateUpdateHandler = { [self] state in
                switch state {
                case .ready: send(Data(head.utf8) + body)
                case .failed, .cancelled: finish(nil)
                // A name that is not there yet may still turn up; nothing else gets better.
                case .waiting(.dns): break
                case .waiting: finish(nil)
                default: break
                }
            }
            connection.start(queue: queue)
            queue.asyncAfter(deadline: .now() + patience) { [self] in
                if !progress.withLock({ $0.sent }) { finish(nil) }
            }
        }
        let answer = try result.get()
        guard let peer = verdict.peer else { throw .cutOff }
        return Reply(status: answer.status, body: answer.body, from: peer, tailscale: answer.tailscale)
    }

    private func send(_ request: Data) {
        progress.withLock { $0.sent = true }
        connection.send(content: request, completion: .idempotent)
        receive(after: Data())
        queue.asyncAfter(deadline: .now() + Self.patienceForReply) { [self] in finish(nil) }
    }

    private func receive(after received: Data) {
        connection.receive(minimumIncompleteLength: 1, maximumLength: Self.pieceOfReply) {
            [self] data, _, ended, error in
            let received = received + (data ?? Data())
            if let answer = Answer(received) {
                finish(answer)
            } else if ended || error != nil || received.count >= Self.longestReply {
                finish(nil)
            } else {
                receive(after: received)
            }
        }
    }

    private func finish(_ answer: Answer?) {
        let (waiting, sent) = progress.withLock { progress in
            defer { progress.waiting = nil }
            return (progress.waiting, progress.sent)
        }
        guard let waiting else { return }
        if let answer {
            waiting.resume(returning: .success(answer))
        } else {
            waiting.resume(returning: .failure(sent ? .cutOff : verdict.refused ? .someoneElse : .outOfReach))
        }
        connection.stateUpdateHandler = nil
        connection.cancel()
    }
}

/// An HTTP reply, nil until all of it has arrived: the other side may take its
/// time to hang up.
private struct Answer {
    let status: Int
    let body: String
    let tailscale: String?

    init?(_ data: Data) {
        guard let end = data.firstRange(of: Data("\r\n\r\n".utf8)) else { return nil }
        let lines = String(decoding: data[..<end.lowerBound], as: UTF8.self).components(separatedBy: "\r\n")
        func header(_ name: String) -> String? {
            lines.first { $0.lowercased().hasPrefix(name.lowercased() + ":") }
                .map { $0.dropFirst(name.count + 1).trimmingCharacters(in: .whitespaces) }
        }
        let length = header("Content-Length").flatMap { Int($0) } ?? 0
        let body = data[end.upperBound...]
        let status = lines[0].split(separator: " ").dropFirst().first.flatMap { Int($0) }
        guard let status, body.count >= length else { return nil }
        self.status = status
        tailscale = header(tailscaleHeader)
        self.body = String(decoding: body, as: UTF8.self)
    }
}

/// Who answered, and whether that is not who was expected.
private final class Verdict: Sendable {
    private struct Seen {
        var peer: Fingerprint?
        var refused = false
    }

    private let seen = Mutex(Seen())

    var peer: Fingerprint? { seen.withLock { $0.peer } }
    var refused: Bool { seen.withLock { $0.refused } }

    func accepts(_ trust: sec_trust_t, _ expected: Fingerprint?) -> Bool {
        let trust = sec_trust_copy_ref(trust).takeRetainedValue()
        guard let certificate = (SecTrustCopyCertificateChain(trust) as? [SecCertificate])?.first else { return false }
        let peer = Fingerprint(bytes: Array(SHA256.hash(data: SecCertificateCopyData(certificate) as Data)))
        let refused = expected != nil && peer != expected
        seen.withLock { $0 = Seen(peer: peer, refused: refused) }
        return !refused
    }
}
