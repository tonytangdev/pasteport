import Foundation
import PhonePasteAdapters
import PhonePasteCore
import Synchronization
import Testing

/// Pairing with a computer, with a stand-in computer on the other end.
struct PairingTests {
    private static let name = "macbook-pro"
    private let ipad: Identity
    private let macbook: Identity
    private let theirs = [UInt8](repeating: 7, count: 32)

    init() throws {
        ipad = try Identity()
        macbook = try Identity()
    }

    private func network(_ computer: StandInComputer) -> StandInNeighbourhood {
        StandInNeighbourhood(identity: ipad, places: [.named(Self.name): computer.port, .lastSeen: computer.port])
    }

    private func transcript(_ computer: Fingerprint, _ device: Fingerprint) -> Transcript {
        let network = StandInNeighbourhood(identity: ipad, places: [:])
        return Transcript(computer: computer, device: device, sha256: { network.sha256($0) })
    }

    /// Answers one confirmation after the other with `confirms`.
    private func computer(confirms: [Int], commitment: String? = nil) async throws -> StandInComputer {
        let honest = transcript(macbook.fingerprint, ipad.fingerprint).commitment(to: theirs)
        let commitment = commitment ?? hexFrom(honest)
        let half = hexFrom(theirs)
        let answers = Answers(confirms)
        return try await StandInComputer(as: macbook, tailscale: "100.64.0.10") { path in
            switch path {
            case "/pair": (200, "\(commitment)\n\(Self.name)\n")
            case "/pair/reveal": (200, "\(half)\n")
            default: (answers.next(), "c0ffee\n")
            }
        }
    }

    @Test func `a device confirmed on both screens remembers the computer`() async throws {
        let standIn = try await computer(confirms: [202, 202, 200])
        let step = await pair(withComputerAt: .named(Self.name), as: "iPad", over: network(standIn))
        guard case .compare(let comparison) = step else { return #expect(Bool(false), "no code: \(step)") }

        let network = network(standIn)
        let outcome = await confirm(comparison, over: network)

        #expect(network.computersAddress == "100.64.0.10")
        let ours = [UInt8](repeating: 9, count: 32)
        #expect(comparison.code == transcript(macbook.fingerprint, ipad.fingerprint).code(theirs, ours))
        #expect(
            outcome
                == .paired(
                    PairedComputer(fingerprint: macbook.fingerprint, name: Self.name, identifier: "c0ffee")))
        #expect(await standIn.received.first?.body == "iPad\n\n")
    }

    @Test func `a computer that breaks its commitment is not paired and no code is shown`() async throws {
        let cheating = try await computer(confirms: [200], commitment: String(repeating: "0", count: 64))

        let step = await pair(withComputerAt: .named(Self.name), as: "iPad", over: network(cheating))

        #expect(step == .failed("Something is wrong with that computer, so nothing was paired"))
    }

    @Test func `a refusal on the computer is told to the person here`() async throws {
        let standIn = try await computer(confirms: [202, 403])
        let step = await pair(withComputerAt: .named(Self.name), as: "iPad", over: network(standIn))
        guard case .compare(let comparison) = step else { return #expect(Bool(false), "no code: \(step)") }

        let outcome = await confirm(comparison, over: network(standIn))

        #expect(outcome == .failed("Pairing was cancelled on your computer"))
    }

    @Test func `another computer that takes over while pairing is turned away`() async throws {
        let standIn = try await computer(confirms: [200])
        let step = await pair(withComputerAt: .named(Self.name), as: "iPad", over: network(standIn))
        guard case .compare(let comparison) = step else { return #expect(Bool(false), "no code: \(step)") }
        let impostor = try await StandInComputer(as: Identity(), status: 200, reply: "c0ffee")

        let outcome = await confirm(comparison, over: network(impostor))

        #expect(outcome == .failed("Lost your computer. Are both on the same Wi-Fi, or on Tailscale?"))
        #expect(await impostor.received.isEmpty)
    }

    @Test func `a computer is found by its Tailscale name or address and nowhere else`() async {
        let computer = Place.tailscale("100.64.0.10")

        #expect(await tailnetPlace(typed: " 100.64.0.10 ", lookUp: { [$0] }) == computer)
        let both = ["192.168.1.10", "100.64.0.10"]
        #expect(await tailnetPlace(typed: "mac.tail1234.ts.net", lookUp: { _ in both }) == computer)
        #expect(await tailnetPlace(typed: "example.com", lookUp: { _ in ["203.0.113.5"] }) == nil)
        #expect(await tailnetPlace(typed: "nobody", lookUp: { _ in [] }) == nil)
        #expect(await tailnetPlace(typed: " ", lookUp: { [$0] }) == nil)
    }

    @Test func `a device paired by a typed address stays there until both have confirmed`() async throws {
        let place = Place.tailscale("100.64.0.10")
        let standIn = try await computer(confirms: [202, 200])
        let network = StandInNeighbourhood(identity: ipad, places: [place: standIn.port])
        let step = await pair(withComputerAt: place, as: "iPad", over: network)
        guard case .compare(let comparison) = step else { return #expect(Bool(false), "no code: \(step)") }

        guard case .paired = await confirm(comparison, over: network) else {
            return #expect(Bool(false), "not paired")
        }
        #expect(network.computersAddress == "100.64.0.10")
    }

    @Test func `every shared example gives the agreed commitment and code`() throws {
        let file = URL(filePath: #filePath).appending(path: "../../../../../protocol/pairing.txt").standardized
        let examples = try String(contentsOf: file, encoding: .utf8).split(separator: "\n")
            .filter { !$0.hasPrefix("#") }.map { $0.split(separator: " ").map(String.init) }

        for example in examples {
            let computer = try #require(Fingerprint(hex: example[0]))
            let device = try #require(Fingerprint(hex: example[1]))
            let halves = try example[2...3].map { try #require(bytesFrom(hex: $0)) }
            let transcript = transcript(computer, device)
            #expect(hexFrom(transcript.commitment(to: halves[0])) == example[4])
            #expect(transcript.code(halves[0], halves[1]) == example[5])
        }
        #expect(!examples.isEmpty)
    }
}

private final class Answers: Sendable {
    private let left: Mutex<[Int]>

    init(_ answers: [Int]) { left = Mutex(answers) }

    func next() -> Int { left.withLock { $0.isEmpty ? 500 : $0.removeFirst() } }
}
