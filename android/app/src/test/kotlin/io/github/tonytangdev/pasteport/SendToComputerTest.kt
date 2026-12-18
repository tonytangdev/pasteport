package io.github.tonytangdev.pasteport

import com.sun.net.httpserver.HttpServer
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Test
import java.net.InetSocketAddress

/** Sending to a computer, with a stand-in computer on the other end. */
class SendToComputerTest {
    private class Received(val method: String, val path: String, val contentType: String?, val body: String)

    private val received = mutableListOf<Received>()
    private var computer: HttpServer? = null

    /** Starts a stand-in computer that answers every send the same way; returns its address. */
    private fun computerThatReplies(status: Int, reply: String): String {
        val server = HttpServer.create(InetSocketAddress("127.0.0.1", 0), 0)
        server.createContext("/") { exchange ->
            received += Received(
                exchange.requestMethod,
                exchange.requestURI.path,
                exchange.requestHeaders.getFirst("Content-Type"),
                exchange.requestBody.readBytes().toString(Charsets.UTF_8),
            )
            val bytes = reply.toByteArray()
            exchange.sendResponseHeaders(status, bytes.size.toLong())
            exchange.responseBody.use { it.write(bytes) }
        }
        server.start()
        computer = server
        return "127.0.0.1:${server.address.port}"
    }

    @After
    fun stopComputer() {
        computer?.stop(0)
    }

    @Test
    fun `a link the computer opened is reported as opened`() {
        val address = computerThatReplies(200, "opened")

        val delivery = sendToComputer(address, "https://example.com/article?id=7")

        assertEquals(Delivery.Opened, delivery)
        val request = received.single()
        assertEquals("POST", request.method)
        assertEquals("/send", request.path)
        assertEquals("https://example.com/article?id=7", request.body)
    }

    @Test
    fun `text the computer copied is reported as copied`() {
        val address = computerThatReplies(200, "copied")

        assertEquals(Delivery.Copied, sendToComputer(address, "482913"))
    }

    @Test
    fun `text arrives exactly as written, in any language`() {
        val address = computerThatReplies(200, "copied")

        sendToComputer(address, "pässwörd ☕ 密码")

        assertEquals("pässwörd ☕ 密码", received.single().body)
        assertEquals("text/plain; charset=utf-8", received.single().contentType)
    }

    @Test
    fun `a computer that does not allow this phone says so`() {
        val address = computerThatReplies(403, "this device is not allowed to send here")

        val delivery = sendToComputer(address, "482913")

        assertEquals(Delivery.Failed("That computer does not allow this phone to send to it"), delivery)
    }

    @Test
    fun `a computer that could not do it says so`() {
        val address = computerThatReplies(500, "the computer could not do that")

        val delivery = sendToComputer(address, "482913")

        assertEquals(Delivery.Failed("Your computer received it but could not use it"), delivery)
    }

    @Test
    fun `a computer that is off or out of reach is reported, not waited on forever`() {
        val address = computerThatReplies(200, "copied")
        stopComputer()

        val delivery = sendToComputer(address, "482913")

        assertEquals(
            Delivery.Failed("Could not reach your computer. Is Tailscale on, and pasteport running there?"),
            delivery,
        )
    }

    @Test
    fun `nothing is sent when there is nothing to send`() {
        val address = computerThatReplies(200, "copied")

        val delivery = sendToComputer(address, "  \n")

        assertEquals(Delivery.Failed("Nothing to send"), delivery)
        assertEquals(0, received.size)
    }

    @Test
    fun `sending before a computer is chosen asks for one`() {
        assertEquals(
            Delivery.Failed("Open pasteport and enter your computer's address first"),
            sendToComputer("  ", "482913"),
        )
    }

    @Test
    fun `an address that cannot be a computer is rejected`() {
        assertEquals(
            Delivery.Failed("That computer address does not look right"),
            sendToComputer("not an address", "482913"),
        )
    }

    @Test
    fun `a computer can be given as a name, an address, or a full link`() {
        assertEquals("http://100.64.0.10:7777/send", endpointOf("100.64.0.10"))
        assertEquals("http://macbook-pro:7777/send", endpointOf(" macbook-pro "))
        assertEquals("http://100.64.0.10:8123/send", endpointOf("100.64.0.10:8123"))
        assertEquals("http://100.64.0.10:7777/send", endpointOf("http://100.64.0.10:7777/send"))
        assertEquals("http://mac.tail1234.ts.net:7777/send", endpointOf("mac.tail1234.ts.net"))
    }

    @Test
    fun `the computer is recognised by its name or address alone`() {
        assertEquals("100.64.0.10", hostOf("100.64.0.10:8123"))
        assertEquals("macbook-pro", hostOf(" macbook-pro "))
        assertEquals(null, hostOf(""))
    }

    @Test
    fun `each delivery has one line to show the sender`() {
        assertEquals("Opened on your computer", Delivery.Opened.message)
        assertEquals("Copied to your computer", Delivery.Copied.message)
        assertEquals("Nothing to send", Delivery.Failed("Nothing to send").message)
    }
}
