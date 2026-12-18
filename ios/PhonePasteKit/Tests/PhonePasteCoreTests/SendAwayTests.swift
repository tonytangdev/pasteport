import PhonePasteAdapters
import PhonePasteCore
import Testing

/// Sending to a paired computer that may be elsewhere, with a stand-in computer on the other end.
struct SendAwayTests {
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

    private func network(
        _ places: [Place: StandInComputer], knows address: String? = "100.64.0.10", hasWifi: Bool = true
    ) -> StandInNeighbourhood {
        StandInNeighbourhood(
            identity: ipad, places: places.mapValues(\.port), computersAddress: address, hasWifi: hasWifi)
    }

    @Test func `a computer that is not nearby is reached over Tailscale`() async throws {
        let standIn = try await StandInComputer(as: macbook, status: 200, reply: "copied")
        let network = network([away: standIn])

        #expect(await send("482913", to: computer, over: network) == .copied)
        #expect(network.tried == [.lastSeen, found, away])
        #expect(await standIn.received.count == 1)
    }

    @Test func `on mobile data the computer is not searched for`() async throws {
        let standIn = try await StandInComputer(as: macbook, status: 200, reply: "copied")
        let network = network([away: standIn], hasWifi: false)

        #expect(await send("482913", to: computer, over: network) == .copied)
        #expect(network.tried == [away])
        #expect(await standIn.received.count == 1)
    }

    @Test func `a nearby computer is not sent to over Tailscale`() async throws {
        let standIn = try await StandInComputer(as: macbook, status: 500, reply: "no")
        let network = network([found: standIn, away: standIn])

        _ = await send("482913", to: computer, over: network)

        #expect(await standIn.received.count == 1)
    }

    @Test func `someone else nearby does not keep the computer from being reached`() async throws {
        let impostor = try await StandInComputer(as: Identity(), status: 200, reply: "copied")
        let standIn = try await StandInComputer(as: macbook, status: 200, reply: "copied")

        let delivery = await send("482913", to: computer, over: network([found: impostor, away: standIn]))

        #expect(delivery == .copied)
        #expect(await impostor.received.isEmpty)
    }

    @Test func `someone else at the Tailscale address is sent nothing`() async throws {
        let impostor = try await StandInComputer(as: Identity(), status: 200, reply: "copied")

        let delivery = await send("hunter2", to: computer, over: network([away: impostor]))

        #expect(delivery.message.hasPrefix("Nothing was sent"))
        #expect(await impostor.received.isEmpty)
    }

    @Test(arguments: [
        ("100.64.0.10", "100.64.0.10"), ("192.168.1.10", nil), ("100.128.0.1", nil), ("example.com", nil),
        ("100.64.0", nil),
    ])
    func `a device paired long ago learns the address with its next send`(told: String, kept: String?) async throws {
        let standIn = try await StandInComputer(as: macbook, status: 200, reply: "copied", tailscale: told)
        let network = network([found: standIn], knows: nil)

        #expect(await send("482913", to: computer, over: network) == .copied)
        #expect(network.computersAddress == kept)
    }
}
