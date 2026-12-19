import PhonePasteAdapters
import PhonePasteCore
import Synchronization
import Testing

/// Getting what the computer sent, with a stand-in computer on the other end.
struct CollectingTests {
    private let ipad: Identity
    private let macbook: Identity
    private let computer: PairedComputer
    private let found = Place.named("c0ffee")
    private let away = Place.tailscale("100.64.0.10")

    init() throws {
        ipad = try Identity()
        macbook = try Identity()
        computer = PairedComputer(fingerprint: macbook.fingerprint, name: "macbook-pro", identifier: "c0ffee")
    }

    /// Asks until the person has been told `count` things.
    private func told(_ count: Int, _ network: StandInNeighbourhood) async -> [Arrival] {
        let (arrivals, heard) = AsyncStream.makeStream(of: Arrival.self)
        let asking = Task { [computer] in await keepAsking(computer, over: network) { heard.yield($0) } }
        defer { asking.cancel() }
        var told: [Arrival] = []
        for await arrival in arrivals {
            told.append(arrival)
            if told.count == count { break }
        }
        return told
    }

    private func network(_ places: [Place: StandInComputer], knows address: String? = nil) -> StandInNeighbourhood {
        StandInNeighbourhood(identity: ipad, places: places.mapValues(\.port), computersAddress: address)
    }

    /// Gives one reply after the other, then says that there is nothing.
    private func standIn(_ replies: [(Int, String)?], tailscale: String? = nil) async throws -> StandInComputer {
        let left = Mutex(replies)
        return try await StandInComputer(as: macbook, tailscale: tailscale) { _ in
            left.withLock { $0.isEmpty ? (200, "nothing V\n") : $0.removeFirst() }
        }
    }

    @Test func `text from the computer arrives exactly as it was sent`() async throws {
        let standIn = try await standIn([(200, "text\npässwörd ☕\n\nlink 密码")])

        #expect(await told(2, network([found: standIn])) == [.text("pässwörd ☕\n\nlink 密码"), .nothing(key: "V")])
        let request = try #require(await standIn.received.first)
        #expect(request.path == "/collect")
        #expect(request.from == ipad.fingerprint)
    }

    @Test func `the largest text a computer may send arrives whole`() async throws {
        let largest = String(repeating: "a", count: 1_048_576)
        let standIn = try await standIn([(200, "text\n" + largest)])

        #expect(await told(1, network([found: standIn])) == [.text(largest)])
    }

    @Test func `a link is offered and shown by its site only`() async throws {
        let standIn = try await standIn([(200, "link example.com\nhttps://example.com/in?token=hunter2")])

        let arrival = try #require(await told(1, network([found: standIn])).first)

        #expect(arrival == .link("https://example.com/in?token=hunter2", site: "example.com"))
        #expect(!(arrival.title + arrival.advice).contains("hunter2"))
    }

    @Test func `nothing but a web page is ever offered as a link`() async throws {
        let standIn = try await standIn([(200, "link example.com\ntel:112")])

        #expect(await told(1, network([found: standIn])) == [.text("tel:112")])
    }

    @Test func `away from the Wi-Fi the computer is asked over Tailscale`() async throws {
        let standIn = try await standIn([(200, "text\n482913")])

        #expect(await told(1, network([away: standIn], knows: "100.64.0.10")) == [.text("482913")])
    }

    @Test func `the computer says where it is when away while being asked`() async throws {
        let standIn = try await standIn([], tailscale: "100.64.0.10")
        let network = network([found: standIn])

        #expect(await told(1, network) == [.nothing(key: "V")])
        #expect(network.computersAddress == "100.64.0.10")
    }

    @Test func `someone else in its place is not asked for anything`() async throws {
        let impostor = try await StandInComputer(as: Identity(), status: 200, reply: "text\nhello")

        let arrival = try #require(await told(1, network([found: impostor])).first)

        #expect(arrival == .failed(.someoneElse))
        #expect(await impostor.received.isEmpty)
    }

    @Test func `a computer that removed this device asks to pair again`() async throws {
        let standIn = try await standIn([(403, "no")])

        #expect(await told(1, network([found: standIn])) == [.failed(.forgotten)])
    }

    @Test func `a computer that is out of reach once is not reported`() async throws {
        let standIn = try await standIn([nil, (200, "text\n482913")])

        #expect(await told(1, network([found: standIn])) == [.text("482913")])
    }

    @Test func `a computer that stays out of reach is reported`() async throws {
        #expect(await told(1, network([:])) == [.failed(.outOfReach)])
    }

    @Test func `a computer too old to send here counts as having sent nothing`() async throws {
        let standIn = try await standIn([(404, "")])

        #expect(await told(1, network([found: standIn])) == [.nothing(key: nil)])
    }

    @Test(arguments: [("nothing 2\n", "2"), ("nothing\n", nil), ("nothing press anything you like\n", nil)])
    func `the computer says which key sends here`(reply: String, key: String?) async throws {
        let standIn = try await standIn([(200, reply)])

        #expect(await told(1, network([found: standIn])) == [.nothing(key: key)])
    }
}
