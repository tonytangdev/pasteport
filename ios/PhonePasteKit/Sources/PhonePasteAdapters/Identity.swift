import CryptoKit
import Foundation
import PhonePasteCore
import Security

/// This device's key and certificate. iOS can use a certificate but not make
/// one, so the few fields of a self-signed one are written out here.
public struct Identity: Sendable {
    private static let keyLength = 32
    private static let algorithm = DER.sequence(DER.object([0x2A, 0x86, 0x48, 0xCE, 0x3D, 0x04, 0x03, 0x02]))

    /// Both halves, to keep in the keychain.
    public let kept: Data
    let certificate: Data
    private let key: P256.Signing.PrivateKey

    public init() throws {
        key = P256.Signing.PrivateKey()
        certificate = try Self.certificate(for: key)
        kept = key.rawRepresentation + certificate
    }

    public init(kept: Data) throws {
        key = try P256.Signing.PrivateKey(rawRepresentation: kept.prefix(Self.keyLength))
        certificate = Data(kept.dropFirst(Self.keyLength))
        self.kept = kept
    }

    public var fingerprint: Fingerprint { Fingerprint(bytes: Array(SHA256.hash(data: certificate))) }

    /// For the system's TLS.
    public func forTLS() -> sec_identity_t? {
        let attributes =
            [kSecAttrKeyType: kSecAttrKeyTypeECSECPrimeRandom, kSecAttrKeyClass: kSecAttrKeyClassPrivate]
            as CFDictionary
        guard let certificate = SecCertificateCreateWithData(nil, certificate as CFData),
            let key = SecKeyCreateWithData(key.x963Representation as CFData, attributes, nil),
            let identity = SecIdentityCreate(nil, certificate, key)
        else { return nil }
        return sec_identity_create(identity)
    }

    private static func certificate(for key: P256.Signing.PrivateKey) throws -> Data {
        let commonName = DER.sequence(DER.object([0x55, 0x04, 0x03]), DER.tagged(0x0C, Data("phonepaste".utf8)))
        let name = DER.sequence(DER.tagged(0x31, commonName))
        // Nobody looks at the dates: the fingerprint is what is trusted.
        let validity = DER.sequence(
            DER.tagged(0x17, Data("250101000000Z".utf8)), DER.tagged(0x18, Data("99991231235959Z".utf8)))
        let curve = DER.sequence(
            DER.object([0x2A, 0x86, 0x48, 0xCE, 0x3D, 0x02, 0x01]),
            DER.object([0x2A, 0x86, 0x48, 0xCE, 0x3D, 0x03, 0x01, 0x07]))
        let content = DER.sequence(
            // Version 3, which the computer insists on.
            DER.tagged(0xA0, DER.tagged(0x02, Data([2]))),
            DER.tagged(0x02, Data([1])),
            algorithm, name, validity, name,
            DER.sequence(curve, DER.bits(key.publicKey.x963Representation)))
        let signature = try key.signature(for: content).derRepresentation
        return DER.sequence(content, algorithm, DER.bits(signature))
    }
}

/// The encoding certificates are written in.
private enum DER {
    static func tagged(_ tag: UInt8, _ content: Data) -> Data {
        let count = content.count
        let length: [UInt8] =
            switch count {
            case ..<0x80: [UInt8(count)]
            case ..<0x100: [0x81, UInt8(count)]
            default: [0x82, UInt8(count >> 8), UInt8(count & 0xFF)]
            }
        return Data([tag] + length) + content
    }

    static func sequence(_ parts: Data...) -> Data { tagged(0x30, parts.reduce(Data(), +)) }
    static func object(_ identifier: [UInt8]) -> Data { tagged(0x06, Data(identifier)) }
    static func bits(_ content: Data) -> Data { tagged(0x03, Data([0]) + content) }
}
