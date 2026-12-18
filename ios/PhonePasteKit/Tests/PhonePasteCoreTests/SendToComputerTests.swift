import PhonePasteAdapters
import PhonePasteCore
import Testing

/// Sending to a paired computer, with a stand-in computer on the other end.
struct SendToComputerTests {
    private let ipad: Identity
    private let macbook: Identity
    private let computer: PairedComputer
    private let found = Place.named("c0ffee")

    init() throws {
        ipad = try Identity()
        macbook = try Identity()
        computer = PairedComputer(fingerprint: macbook.fingerprint, name: "macbook-pro", identifier: "c0ffee")
    }

    private func send(_ content: String, _ places: [Place: StandInComputer]) async -> Delivery {
        let network = StandInNeighbourhood(identity: ipad, places: places.mapValues(\.port))
        return await PhonePasteCore.send(content, to: computer, over: network)
    }

    @Test func `a link the computer opened is reported as opened`() async throws {
        let standIn = try await StandInComputer(as: macbook, status: 200, reply: "opened")

        let delivery = await send("https://example.com/article?id=7", [found: standIn])

        #expect(delivery == .opened)
        let request = try #require(await standIn.received.first)
        #expect(request.path == "/send")
        #expect(request.from == ipad.fingerprint)
        #expect(request.body == "https://example.com/article?id=7")
    }

    @Test func `text arrives exactly as written, in any language`() async throws {
        let standIn = try await StandInComputer(as: macbook, status: 200, reply: "copied")

        let delivery = await send(" pässwörd ☕ 密码\n", [found: standIn])

        #expect(delivery == .copied)
        let request = try #require(await standIn.received.first)
        #expect(request.body == " pässwörd ☕ 密码\n")
        #expect(request.contentType == "text/plain; charset=utf-8")
    }

    @Test func `nothing is sent to a computer with another certificate`() async throws {
        let impostor = try await StandInComputer(as: Identity(), status: 200, reply: "copied")

        let delivery = await send("hunter2", [found: impostor])

        #expect(delivery.message.hasPrefix("Nothing was sent"))
        #expect(delivery.whereabouts == .here)
        #expect(await impostor.received.isEmpty)
    }

    @Test func `a computer that moved is found again`() async throws {
        let someoneElse = try await StandInComputer(as: Identity(), status: 200, reply: "copied")
        let standIn = try await StandInComputer(as: macbook, status: 200, reply: "copied")

        let delivery = await send("482913", [.lastSeen: someoneElse, found: standIn])

        #expect(delivery == .copied)
        #expect(await someoneElse.received.isEmpty)
    }

    @Test func `a send that may have arrived is not sent again`() async throws {
        let breaking = try await StandInComputer(as: macbook) { _ in nil }

        let delivery = await send("https://example.com", [.lastSeen: breaking, found: breaking])

        #expect(delivery.message.contains("Check on your computer"))
        #expect(delivery.whereabouts == .unknown)
        #expect(await breaking.received.count == 1)
    }

    @Test(arguments: [
        (403, Problem.forgotten), (500, .unusable),
    ])
    func `a computer that refuses or fails says so`(status: Int, problem: Problem) async throws {
        let standIn = try await StandInComputer(as: macbook, status: status, reply: "no")

        #expect(await send("482913", [found: standIn]) == .failed(problem))
    }

    @Test func `a computer that is off or out of reach is reported`() async {
        // Port 1 is reserved and nothing listens there.
        let network = StandInNeighbourhood(identity: ipad, places: [.lastSeen: 1])

        let delivery = await PhonePasteCore.send("482913", to: computer, over: network)

        #expect(delivery.message.hasPrefix("Could not reach your computer"))
        #expect(delivery.whereabouts == .here)
    }

    @Test func `nothing is sent when there is nothing to send`() async throws {
        let standIn = try await StandInComputer(as: macbook, status: 200, reply: "copied")

        #expect(await send("  \n", [found: standIn]) == .failed(.nothingToSend))
        #expect(await standIn.received.isEmpty)
    }

    @Test func `sending before pairing asks to pair`() async {
        let network = StandInNeighbourhood(identity: ipad, places: [:])

        let delivery = await PhonePasteCore.send("482913", to: nil, over: network)

        #expect(delivery == .failed(.notPaired))
    }

    @Test func `only a problem that pairing solves asks to pair again`() {
        let solved = [Problem.notPaired, .someoneElse, .forgotten]
        let others = [Problem.nothingToSend, .outOfReach, .cutOff, .unusable, .locked]

        #expect(solved.allSatisfy { $0.needsPairing && Delivery.failed($0).message.lowercased().contains("pair") })
        #expect(!others.contains { $0.needsPairing })
    }

    @Test func `a page shared with its title is sent as its link`() {
        #expect(whatToSend(links: ["https://example.com"], texts: ["Example"]) == "https://example.com")
        #expect(whatToSend(links: [], texts: ["482913"]) == "482913")
    }
}
