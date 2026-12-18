import PasteportCore
import Testing

/// Sending to a computer, with a stand-in computer on the other end.
struct SendToComputerTests {
    private let computer = Computer(entered: "100.64.0.10")
    private let outsideTailnet = Delivery.failed("That computer is not on your tailnet. Is Tailscale on?")

    @Test func `a link the computer opened is reported as opened`() async throws {
        let standIn = try await StandInComputer(status: 200, reply: "opened")

        let delivery = await send(
            "https://example.com/article?id=7", to: computer, over: StandInTailnet(port: standIn.port))

        #expect(delivery == .opened)
        let request = try #require(await standIn.received.first)
        #expect(request.requestLine == "POST /send HTTP/1.1")
        #expect(request.body == "https://example.com/article?id=7")
    }

    @Test func `text arrives exactly as written, in any language`() async throws {
        let standIn = try await StandInComputer(status: 200, reply: "copied")

        let delivery = await send(" pässwörd ☕ 密码\n", to: computer, over: StandInTailnet(port: standIn.port))

        #expect(delivery == .copied)
        let request = try #require(await standIn.received.first)
        #expect(request.body == " pässwörd ☕ 密码\n")
        #expect(request.contentType == "text/plain; charset=utf-8")
    }

    @Test(arguments: [
        (403, "That computer does not allow this device to send to it"),
        (500, "Your computer received it but could not use it"),
    ])
    func `a computer that refuses or fails says so`(status: Int, reason: String) async throws {
        let standIn = try await StandInComputer(status: status, reply: "no")

        let delivery = await send("482913", to: computer, over: StandInTailnet(port: standIn.port))

        #expect(delivery == .failed(reason))
    }

    @Test func `a computer that is off or out of reach is reported`() async {
        // Port 1 is reserved and nothing listens there.
        let delivery = await send("482913", to: computer, over: StandInTailnet(port: 1))

        #expect(
            delivery == .failed("Could not reach your computer. Is Tailscale on, and pasteport running there?"))
    }

    @Test func `nothing is sent when there is nothing to send`() async throws {
        let standIn = try await StandInComputer(status: 200, reply: "copied")

        let delivery = await send("  \n", to: computer, over: StandInTailnet(port: standIn.port))

        #expect(delivery == .failed("Nothing to send"))
        #expect(await standIn.received.isEmpty)
    }

    @Test func `sending before a computer is chosen asks for one`() async {
        let delivery = await send("482913", to: Computer(entered: "  "), over: StandInTailnet(port: 1))

        #expect(delivery == .failed("Open pasteport and enter your computer's address first"))
    }

    @Test(arguments: ["not an address", "macbook-pro:99999", "macbook-pro:0", "https://macbook-pro"])
    func `an address that cannot be a computer is rejected`(entered: String) async {
        let delivery = await send("482913", to: Computer(entered: entered), over: StandInTailnet(port: 1))

        #expect(delivery == .failed("That computer address does not look right"))
    }

    @Test(arguments: ["printer", "192.168.1.10", "100.63.255.255", "100.128.0.1"])
    func `nothing is sent to a computer outside the tailnet`(entered: String) async throws {
        let standIn = try await StandInComputer(status: 200, reply: "copied")
        let tailnet = StandInTailnet(port: standIn.port, names: ["printer": ["192.168.1.10"]])

        let delivery = await send("482913", to: Computer(entered: entered), over: tailnet)

        #expect(delivery == outsideTailnet)
        #expect(await standIn.received.isEmpty)
    }

    @Test(arguments: [
        ("100.64.0.10", 7777),
        (" macbook-pro ", 7777),
        ("100.64.0.10:8123", 8123),
        ("http://100.64.0.10:7777/send", 7777),
        ("mac.tail1234.ts.net", 7777),
    ])
    func `a computer can be given as a name, an address, or a full link`(entered: String, port: UInt16) async throws {
        let tailnet = RecordingTailnet()

        _ = await send("482913", to: Computer(entered: entered), over: tailnet)

        let address = try #require(IPv4Address("100.64.0.10"))
        #expect(await tailnet.endpoints == [Endpoint(address: address, port: port)])
    }

    @Test func `a page shared with its title is sent as its link`() {
        #expect(whatToSend(links: ["https://example.com"], texts: ["Example"]) == "https://example.com")
        #expect(whatToSend(links: [], texts: ["482913"]) == "482913")
    }
}
