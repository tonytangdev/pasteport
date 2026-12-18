package io.github.tonytangdev.pasteport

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
        StandInComputer(identity) { _, _ -> status to reply }.also { started += it }

    private class StandInNeighbourhood(
        override var lastAddress: InetSocketAddress? = null,
        private val found: InetSocketAddress? = null,
    ) : Neighbourhood {
        override fun find(identifier: String) = found.takeIf { identifier == "c0ffee" }
    }

    private fun send(content: String, neighbourhood: Neighbourhood, computer: PairedComputer? = macbook) =
        sendToComputer(computer, content, TestDevices.phone, neighbourhood)

    private fun send(content: String, computer: StandInComputer) =
        send(content, StandInNeighbourhood(found = computer.address))

    private fun reasonOf(delivery: Delivery) = (delivery as Delivery.Failed).reason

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

        assertTrue(reasonOf(delivery).startsWith("Nothing was sent"))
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
    fun `a send that may have arrived is not sent again`() {
        val breaking = StandInComputer(TestDevices.macbook) { _, _ -> error("breaks") }.also { started += it }
        val neighbourhood = StandInNeighbourhood(breaking.address, breaking.address)

        val delivery = send("https://example.com", neighbourhood)

        assertTrue(reasonOf(delivery).contains("Check on your computer"))
        assertEquals(1, breaking.heard.size)
    }

    @Test
    fun `a computer that forgot this phone asks for a new pairing`() {
        val delivery = send("482913", computerThatReplies(403, "this device is not allowed to send here"))

        assertTrue(reasonOf(delivery).contains("Pair with it again"))
    }

    @Test
    fun `a computer that could not do it says so`() {
        val delivery = send("482913", computerThatReplies(500, "the computer could not do that"))

        assertEquals("Your computer received it but could not use it", reasonOf(delivery))
    }

    @Test
    fun `a computer that is off or out of reach is reported`() {
        val gone = computerThatReplies(200, "copied").apply { close() }

        listOf(StandInNeighbourhood(gone.address, gone.address), StandInNeighbourhood()).forEach {
            assertTrue(reasonOf(send("482913", it)).startsWith("Could not reach your computer"))
        }
    }

    @Test
    fun `nothing is sent when there is nothing to send`() {
        val computer = computerThatReplies(200, "copied")

        assertEquals("Nothing to send", reasonOf(send("  \n", computer)))
        assertEquals(0, computer.heard.size)
    }

    @Test
    fun `sending before pairing asks to pair`() {
        val delivery = send("482913", StandInNeighbourhood(), computer = null)

        assertEquals("Open pasteport and pair it with your computer first", reasonOf(delivery))
    }
}
