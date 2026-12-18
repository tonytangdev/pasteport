package io.github.tonytangdev.phonepaste

import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import java.net.InetSocketAddress

/** Sending to a paired computer, with a stand-in computer on the other end. */
class SendToComputerTest {
    private val macbook = PairedComputer(TestDevices.macbook.fingerprint, "macbook-pro", "c0ffee")
    private val started = mutableListOf<StandInComputer>()

    private fun computerThatReplies(status: Int, reply: String, identity: Encryption = TestDevices.macbook) =
        StandInComputer(identity, tailscale = "100.64.0.10") { _, _ -> status to reply }.also { started += it }

    private class StandInNeighbourhood(
        override var lastAddress: InetSocketAddress? = null,
        private val found: InetSocketAddress? = null,
        tailscale: InetSocketAddress? = null,
        override val isOnLocalNetwork: Boolean = true,
    ) : Neighbourhood,
        Tailnet by StandInTailnet(tailscale, listOf("192.168.1.20", "100.64.0.20")) {
        var searches = 0

        override fun find(identifier: String, patienceMillis: Int): InetSocketAddress? {
            searches++
            return found.takeIf { identifier == "c0ffee" }
        }
    }

    private fun send(content: String, neighbourhood: Neighbourhood, computer: PairedComputer? = macbook) =
        sendToComputer(computer, content, TestDevices.phone, neighbourhood)

    private fun send(content: String, computer: StandInComputer) =
        send(content, StandInNeighbourhood(found = computer.address))

    @After
    fun stopComputers() = started.forEach { it.close() }

    @Test
    fun `a link the computer opened is reported as opened`() {
        val computer = computerThatReplies(200, "opened")

        val delivery = send("https://example.com/article?id=7", computer)

        assertEquals(Delivery.Opened, delivery)
        val request = computer.heard.single()
        assertEquals("/send", request.path)
        assertEquals(TestDevices.phone.fingerprint, request.from)
        assertEquals("https://example.com/article?id=7", request.body)
    }

    @Test
    fun `text arrives exactly as written, in any language`() {
        val computer = computerThatReplies(200, "copied")

        assertEquals(Delivery.Copied, send("pässwörd ☕ 密码", computer))

        assertEquals("pässwörd ☕ 密码", computer.heard.single().body)
        assertEquals("text/plain; charset=utf-8", computer.heard.single().contentType)
    }

    @Test
    fun `nothing is sent to a computer with another certificate`() {
        val impostor = computerThatReplies(200, "copied", TestDevices.stranger)

        val delivery = send("hunter2", impostor)

        assertTrue(delivery.message.startsWith("Nothing was sent"))
        assertEquals(Whereabouts.HERE, delivery.whereabouts)
        assertEquals(0, impostor.heard.size)
    }

    @Test
    fun `a computer that moved is found again and remembered there`() {
        val someoneElse = computerThatReplies(200, "copied", TestDevices.stranger)
        val computer = computerThatReplies(200, "copied")
        val neighbourhood = StandInNeighbourhood(someoneElse.address, computer.address)

        assertEquals(Delivery.Copied, send("482913", neighbourhood))

        assertEquals(computer.address, neighbourhood.lastAddress)
        assertEquals(0, someoneElse.heard.size)
    }

    @Test
    fun `a computer still at its last address is not searched for`() {
        val computer = computerThatReplies(200, "copied")

        assertEquals(Delivery.Copied, send("482913", StandInNeighbourhood(lastAddress = computer.address)))
    }

    @Test
    fun `a computer that is not nearby is reached over Tailscale`() {
        val gone = computerThatReplies(200, "copied").apply { close() }
        val computer = computerThatReplies(200, "copied")
        val neighbourhood = StandInNeighbourhood(gone.address, tailscale = computer.address)

        assertEquals(Delivery.Copied, send("482913", neighbourhood))

        assertEquals("the Wi-Fi comes first", 1, neighbourhood.searches)
        assertEquals("only the Wi-Fi has a last address", gone.address, neighbourhood.lastAddress)
    }

    @Test
    fun `on mobile data the computer is not searched for`() {
        val computer = computerThatReplies(200, "copied")
        val neighbourhood = StandInNeighbourhood(tailscale = computer.address, isOnLocalNetwork = false)

        assertEquals(Delivery.Copied, send("482913", neighbourhood))

        assertEquals(0, neighbourhood.searches)
    }

    @Test
    fun `a nearby computer is not sent to over Tailscale`() {
        val nearby = computerThatReplies(500, "the computer could not do that")
        val away = computerThatReplies(200, "copied")

        send("482913", StandInNeighbourhood(found = nearby.address, tailscale = away.address))

        assertEquals(1 to 0, nearby.heard.size to away.heard.size)
    }

    @Test
    fun `someone else nearby does not keep the computer from being reached`() {
        val impostor = computerThatReplies(200, "copied", TestDevices.stranger)
        val computer = computerThatReplies(200, "copied")

        val delivery = send("482913", StandInNeighbourhood(found = impostor.address, tailscale = computer.address))

        assertEquals(Delivery.Copied, delivery)
        assertEquals(0, impostor.heard.size)
    }

    @Test
    fun `someone else at the Tailscale address is sent nothing`() {
        val impostor = computerThatReplies(200, "copied", TestDevices.stranger)

        val delivery = send("hunter2", StandInNeighbourhood(tailscale = impostor.address))

        assertTrue(delivery.message.startsWith("Nothing was sent"))
        assertEquals(0, impostor.heard.size)
    }

    @Test
    fun `a phone paired long ago swaps addresses with its next send`() {
        val computer = computerThatReplies(200, "copied")
        val neighbourhood = StandInNeighbourhood(found = computer.address)

        send("482913", neighbourhood)

        assertEquals("100.64.0.20", computer.heard.single().tailscale)
        assertEquals(InetSocketAddress("100.64.0.10", DEVICE_PORT), neighbourhood.computersAddress)
    }

    @Test
    fun `an address outside the tailnet is not believed`() {
        val tailnet = StandInTailnet()

        listOf("192.168.1.10", "100.128.0.1", "example.com", "100.64.0", "100.64.0.999", "", null).forEach {
            tailnet.hear(it)
            assertEquals(it, null, tailnet.computersAddress)
        }
    }

    @Test
    fun `a send that may have arrived is not sent again`() {
        val breaking = StandInComputer(TestDevices.macbook) { _, _ -> error("breaks") }.also { started += it }
        val neighbourhood = StandInNeighbourhood(breaking.address, breaking.address)

        val delivery = send("https://example.com", neighbourhood)

        assertTrue(delivery.message.contains("Check on your computer"))
        assertEquals(Whereabouts.UNKNOWN, delivery.whereabouts)
        assertEquals(1, breaking.heard.size)
    }

    @Test
    fun `a computer that forgot this phone asks for a new pairing`() {
        val delivery = send("482913", computerThatReplies(403, "this device is not allowed to send here"))

        assertTrue(delivery.message.contains("Pair with it again"))
    }

    @Test
    fun `a computer that could not do it says so`() {
        val delivery = send("482913", computerThatReplies(500, "the computer could not do that"))

        assertEquals(Delivery.Failed(Problem.UNUSABLE), delivery)
    }

    @Test
    fun `a computer that is off or out of reach is reported`() {
        val gone = computerThatReplies(200, "copied").apply { close() }

        listOf(StandInNeighbourhood(gone.address, gone.address), StandInNeighbourhood()).forEach {
            assertTrue(send("482913", it).message.startsWith("Could not reach your computer"))
        }
    }

    @Test
    fun `nothing is sent when there is nothing to send`() {
        val computer = computerThatReplies(200, "copied")

        assertEquals(Delivery.Failed(Problem.NOTHING_TO_SEND), send("  \n", computer))
        assertEquals(0, computer.heard.size)
    }

    @Test
    fun `sending before pairing asks to pair`() {
        val delivery = send("482913", StandInNeighbourhood(), computer = null)

        assertEquals(Delivery.Failed(Problem.NOT_PAIRED), delivery)
    }

    @Test
    fun `only a problem that pairing solves asks to pair again`() {
        val (solved, others) = Problem.entries.partition { it.needsPairing }

        assertEquals(listOf(Problem.NOT_PAIRED, Problem.SOMEONE_ELSE, Problem.FORGOTTEN), solved)
        assertTrue(solved.all { "pair" in Delivery.Failed(it).message.lowercase() })
        assertTrue(others.none { "pair " in Delivery.Failed(it).message.lowercase() })
    }
}
